import hashlib
import io
import json
import zipfile
from unittest.mock import patch
import host_effect_github as producer


RUN_ID, ATTEMPT, SHA = 8123, 2, "a" * 40
ARTIFACT_ID = 4567
NAME = f"kle-host-effect-{RUN_ID}-{ATTEMPT}-linux"
JOB = f"{producer.JOB_NAME} (linux)"
OLD_FORMATS = (producer.LEGACY_FORMAT, producer.DOCUMENT_FORMAT)
CURRENT_FORMATS = (*OLD_FORMATS, producer.UNGROUP_FORMAT, producer.TRANSFER_FORMAT,
                   producer.POSITION_FORMAT)


def zip_bytes(*, document=False):
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as archive:
        archive.writestr("host-effect.json", b"authenticated record")
        if document:
            archive.writestr(producer.DOCUMENT_MEMBER, b"original document evidence")
    return buffer.getvalue()


RAW = zip_bytes()
HOST_EFFECT = b"authenticated record"
PROVENANCE = dict(schema="kle.host-effect.provenance.v1", checkout_sha=SHA, run_id=RUN_ID,
                  run_attempt=ATTEMPT, runner_profile="linux",
                  host_effect_sha256=hashlib.sha256(HOST_EFFECT).hexdigest())
MARKER = producer.PROVENANCE_MARKER + json.dumps(PROVENANCE, sort_keys=True, separators=(",", ":"))


def run(**changes):
    value = dict(id=RUN_ID, run_attempt=ATTEMPT, repository={"full_name": producer.REPO},
                 head_repository={"full_name": producer.REPO}, event="workflow_dispatch",
                 path=producer.WORKFLOW, head_sha=SHA, status="completed", conclusion="success",
                 workflow_id=91)
    value.update(changes)
    return value


def job(**changes):
    steps = [dict(name=name, number=index, status="completed", conclusion="success")
             for index, name in enumerate(producer.STEP_ORDER, 1)]
    value = dict(id=22, name=JOB, run_id=RUN_ID, run_attempt=ATTEMPT,
                 head_sha=SHA, status="completed", conclusion="success", labels=["ubuntu-latest"],
                 runner_group_name="GitHub Actions", steps=steps)
    value.update(changes)
    return value


def format_job(formats, selected, *, after_capture=False):
    steps = job()["steps"]
    markers = [dict(name=producer.FORMAT_STEPS[key], status="completed",
                    conclusion="success" if key == selected else "skipped") for key in formats]
    position = 2 if after_capture else 1
    steps[position:position] = markers
    return job(steps=[dict(step, number=number) for number, step in enumerate(steps, 1)])


def artifact(**changes):
    value = dict(id=ARTIFACT_ID, name=NAME, expired=False, size_in_bytes=len(RAW),
                 workflow_run={"id": RUN_ID, "head_sha": SHA},
                 digest="sha256:" + hashlib.sha256(RAW).hexdigest())
    value.update(changes)
    return value


def upload_log(name=NAME, artifact_id=ARTIFACT_ID, step="Upload host effect artifact"):
    return (f"{JOB}\tVerify host effect\t2026-11-11T00:00:00Z {MARKER}\n"
            f"{JOB}\t{step}\t2026-11-11T00:00:01Z Artifact {name} has been successfully uploaded! "
            f"Final size is {len(RAW)} bytes. Artifact ID is {artifact_id}.\n").encode()


def _aggregate_result(profile, *, run_id=RUN_ID, attempt=ATTEMPT, candidate_sha=SHA,
                      runner_profile=None, job_id=None, artifact_id=None):
    index = list(producer.RUNNERS).index(profile)
    return dict(run_id=run_id, run_attempt=attempt, candidate_sha=candidate_sha,
                runner_profile=profile if runner_profile is None else runner_profile,
                job_id=22 + index if job_id is None else job_id,
                artifact_id=ARTIFACT_ID + index if artifact_id is None else artifact_id)


class ProducerFixture:
    def configured(self, *, runs=None, jobs=None, artifacts=None, log=None, archive=RAW):
        responses = [run() if runs is None else runs, {"id": 91, "path": producer.WORKFLOW}]
        def api(endpoint, **kwargs):
            if endpoint.endswith("/zip"):
                return archive
            return responses.pop(0)
        pages = [([job()] if jobs is None else jobs),
                 ([artifact()] if artifacts is None else artifacts)]
        def page_items(endpoint, key):
            return pages.pop(0)
        return (patch.object(producer, "api", side_effect=api),
                patch.object(producer, "page_items", side_effect=page_items),
                patch.object(producer, "logs", return_value=(upload_log() if log is None else log, 0)))

    def _check_selected_archive_format(self):
        selected_job = format_job(OLD_FORMATS, producer.DOCUMENT_FORMAT)
        raw = zip_bytes(document=True)
        new = artifact(digest="sha256:" + hashlib.sha256(raw).hexdigest(), size_in_bytes=len(raw))
        mocks = self.configured(jobs=[selected_job], archive=raw, artifacts=[new])
        with mocks[0], mocks[1], mocks[2]:
            result = producer.verify(RUN_ID, ATTEMPT, SHA, "linux")
        self.assertEqual(result["archive_format"], producer.DOCUMENT_FORMAT)
        self.assertEqual(result["files"][producer.DOCUMENT_MEMBER], b"original document evidence")
        mocks = self.configured(jobs=[selected_job])
        with mocks[0], mocks[1], mocks[2], self.assertRaisesRegex(ValueError, "selected diagnostic format"):
            producer.verify(RUN_ID, ATTEMPT, SHA, "linux")
        mocks = self.configured(archive=raw, artifacts=[new])
        with mocks[0], mocks[1], mocks[2], self.assertRaisesRegex(ValueError, "selected diagnostic format"):
            producer.verify(RUN_ID, ATTEMPT, SHA, "linux")
        both = format_job(OLD_FORMATS, producer.DOCUMENT_FORMAT)
        both["steps"][1]["conclusion"] = "success"
        mocks = self.configured(jobs=[both])
        with mocks[0], mocks[1], mocks[2], self.assertRaisesRegex(ValueError, "exactly one selected"):
            producer.verify(RUN_ID, ATTEMPT, SHA, "linux")


def invalid_format_jobs():
    ungroup = producer.UNGROUP_FORMAT
    current = CURRENT_FORMATS
    invalid = {
        "old-singleton": format_job(OLD_FORMATS[:1], producer.LEGACY_FORMAT),
        "ungroup-singleton": format_job((ungroup,), ungroup),
        "missing-legacy": format_job(current[1:], ungroup),
        "missing-document": format_job((current[0], *current[2:]), ungroup),
        "missing-transfer": format_job(current[:3], ungroup),
        "duplicate-old-marker": format_job((*current, OLD_FORMATS[0]), producer.LEGACY_FORMAT),
        "duplicate-transfer": format_job((*current, producer.TRANSFER_FORMAT), producer.TRANSFER_FORMAT),
        "position-without-marker-set": format_job((producer.POSITION_FORMAT,), producer.POSITION_FORMAT),
        "position-selected-in-old-set": format_job(current[:-1], producer.POSITION_FORMAT),
        "none-selected": format_job(current, None),
        "after-capture": format_job(current, ungroup, after_capture=True),
    }
    normal_job = format_job(current, ungroup)
    capture_index = next(index for index, step in enumerate(normal_job["steps"])
                         if step["name"] == producer.STEP_ORDER[1])
    capture_number = normal_job["steps"][capture_index]["number"]
    for label, position, changes in (
        ("two-selected", 1, {"conclusion": "success"}),
        ("marker-failed", 2, {"conclusion": "failure"}),
        ("duplicate-number", 2, {"number": 2}),
        ("number-after-capture", 3, {"number": capture_number + 1}),
        ("capture-failed", capture_index, {"conclusion": "failure"}),
    ):
        invalid[label] = format_job(current, ungroup)
        invalid[label]["steps"][position].update(changes)
    invalid["missing-capture"] = format_job(current, ungroup)
    capture_index = next(index for index, step in enumerate(invalid["missing-capture"]["steps"])
                         if step["name"] == producer.STEP_ORDER[1])
    del invalid["missing-capture"]["steps"][capture_index]
    invalid["duplicate-capture"] = format_job(current, ungroup)
    capture_index = next(index for index, step in enumerate(invalid["duplicate-capture"]["steps"])
                         if step["name"] == producer.STEP_ORDER[1])
    invalid["duplicate-capture"]["steps"].append(
        invalid["duplicate-capture"]["steps"][capture_index].copy())
    return invalid
