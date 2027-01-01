use crate::host::HostError;
use katana_ui_core::text_surface::TextSurfaceScrollRequestToken;
use std::sync::atomic::{AtomicU64, Ordering};

/* WHY: rootや文書の再作成、State cloneで配送tokenを再利用しない。 */
static NEXT_SCROLL: AtomicU64 = AtomicU64::new(0);

pub(super) fn next() -> Result<TextSurfaceScrollRequestToken, HostError> {
    reserve(&NEXT_SCROLL)
}

fn reserve(issuer: &AtomicU64) -> Result<TextSurfaceScrollRequestToken, HostError> {
    let mut serial = issuer.load(Ordering::Relaxed);
    loop {
        let next = serial
            .checked_add(1)
            .ok_or(HostError::SearchNavigationOverflow)?;
        match issuer.compare_exchange_weak(serial, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => {
                return Ok(TextSurfaceScrollRequestToken::new(format!(
                    "kle.host.scroll.{serial}"
                )));
            }
            Err(current) => serial = current,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AtomicU64, HostError, Ordering, next, reserve};
    use std::{sync::Arc, thread};

    #[test]
    fn concurrent_reservations_are_unique_without_losing_increments()
    -> Result<(), Box<dyn std::error::Error>> {
        const WORKERS: usize = 4;
        const TOKENS_PER_WORKER: usize = 8;
        let issuer = Arc::new(AtomicU64::new(0));
        let workers = (0..WORKERS)
            .map(|_| {
                let issuer = Arc::clone(&issuer);
                thread::spawn(move || {
                    (0..TOKENS_PER_WORKER)
                        .map(|_| reserve(&issuer).map_err(|_| "token allocation failed"))
                        .collect::<Result<Vec<_>, _>>()
                })
            })
            .collect::<Vec<_>>();
        let mut tokens = Vec::new();
        for worker in workers {
            for token in worker.join().map_err(|_| "allocator worker panicked")?? {
                assert!(!tokens.contains(&token));
                tokens.push(token);
            }
        }
        assert_eq!(tokens.len(), WORKERS * TOKENS_PER_WORKER);
        assert_eq!(issuer.load(Ordering::Relaxed), tokens.len() as u64);
        Ok(())
    }

    #[test]
    fn overflow_is_checked_without_resetting_the_process_issuer() {
        let issuer = AtomicU64::new(u64::MAX);
        assert!(matches!(
            reserve(&issuer),
            Err(HostError::SearchNavigationOverflow)
        ));
        assert_eq!(issuer.load(Ordering::Relaxed), u64::MAX);
    }

    #[test]
    fn parallel_process_reservations_are_unique() -> Result<(), Box<dyn std::error::Error>> {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(|| {
                    next()
                        .map(|token| token.as_str().to_owned())
                        .map_err(|error| error.to_string())
                })
            })
            .collect();
        let mut tokens = std::collections::HashSet::new();
        for handle in handles {
            let token = handle.join().map_err(|_| "reservation thread failed")??;
            assert!(tokens.insert(token));
        }
        Ok(())
    }
}
