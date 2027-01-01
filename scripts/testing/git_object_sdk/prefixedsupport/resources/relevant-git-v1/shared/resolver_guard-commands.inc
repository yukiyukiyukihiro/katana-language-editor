def watcher_budget():
    # 新しい gtimeout group を作らず、watcher 補助処理自体の有限予算を守る。
    def expired(number, frame):
        raise TimeoutError("watcher receipt helper exceeded one-second budget")
    alarm.signal(alarm.SIGALRM, expired)
    alarm.setitimer(alarm.ITIMER_REAL, 1)


def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument('operation', choices=('prepare', 'verify', 'consume-run', 'collect', 'publish-resource',
        'wait-ready', 'postflight', 'partial', 'snapshot', 'compare', 'check-priority', 'sample-values',
        'bootstrap-owned', 'stop-owned', 'interrupt-owned', 'ack-owned', 'postflight-owned'))
    parser.add_argument('--frame', type=Path, default=FRAME)
    parser.add_argument('--repo', type=Path, default=ROOT)
    parser.add_argument('--output', type=Path)
    parser.add_argument('--baseline', type=Path)
    parser.add_argument('--timeout-pid', type=int)
    parser.add_argument('--sample-id')
    args = parser.parse_args(argv)
    require(args.frame == FRAME and args.repo == ROOT, 'no arbitrary frame/repo')
    require((args.output is None or args.operation == 'snapshot')
            and (args.baseline is None or args.operation == 'compare')
            and (args.timeout_pid is None or args.operation == 'bootstrap-owned')
            and (args.sample_id is None or args.operation == 'sample-values'), 'cross-operation option')
    if args.operation.endswith('-owned'):
        # 意味検査失敗後も、停止は元の認証済timeoutだけへdispatchする。
        owned = owned_module()
        if args.operation == 'bootstrap-owned':
            owned.bootstrap(OUT, args.timeout_pid)
            return
        if args.operation == 'ack-owned':
            raise SystemExit(owned.acknowledge(OUT))
        if args.operation == 'postflight-owned':
            raise SystemExit(owned.postflight(OUT))
        raise SystemExit(owned.stop(OUT, args.operation == 'interrupt-owned'))
    if args.operation == 'sample-values':
        sample_values(args.sample_id)
    elif args.operation == 'check-priority':
        require(os.getpriority(os.PRIO_PROCESS, 0) >= 19, 'nice19 required')
    elif args.operation == 'prepare':
        prepare()
    elif args.operation == 'verify':
        verify_prepared()
    elif args.operation == 'consume-run':
        consume()
    elif args.operation == 'collect':
        try:
            collect()
        except BaseException as exc:
            partial(str(exc))
            raise
    elif args.operation in ('publish-resource', 'wait-ready'):
        if args.operation == 'publish-resource':
            watcher_budget()
        scope = Scope()
        module, _io = import_adapter(scope)
        if args.operation == 'publish-resource':
            module.resolver_publish_resource(scope)
        else:
            module.resolver_wait_ready(scope)
    elif args.operation == 'snapshot':
        require(args.output == OUT / 'fresh-start.json', 'fixed snapshot path')
        dump(args.output, verify_prepared())
    elif args.operation == 'compare':
        require(args.baseline == OUT / 'fresh-start.json', 'fixed baseline')
        if (FRAME / 'resolver-consumed.json').exists():
            Scope()
        else:
            require(load(args.baseline) == verify_prepared(), 'prepared freeze changed')
    elif args.operation == 'partial':
        partial('watcher exit cleanup')
    else:
        postflight()


if __name__ == '__main__':
    try:
        try:
            main()
        except TimeoutError:
            raise
        except (ValueError, OSError, KeyError, TypeError, subprocess.SubprocessError) as error:
            print('resolver failed: ' + str(error), file=sys.stderr)
            raise SystemExit(1)
    except TimeoutError:
        # 単発alarm消費後は、失敗出力や終了時flushでもwatcherを待たせない。
        os._exit(1)
