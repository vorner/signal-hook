use async_io::Timer;
use futures_lite::{future, StreamExt};

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use signal_hook::consts::SIGUSR1;
use signal_hook::low_level::raise;
use signal_hook_async_std::Signals;

#[test]
fn next_returns_recieved_signal() {
    let _lock = serial_test::lock();

    async_io::block_on(async {
        let mut signals = Signals::new([SIGUSR1]).unwrap();
        raise(SIGUSR1).unwrap();

        let signal = signals.next().await;

        assert_eq!(signal, Some(SIGUSR1));
    });
}

#[test]
fn close_signal_stream() {
    let _lock = serial_test::lock();

    async_io::block_on(async {
        let mut signals = Signals::new([SIGUSR1]).unwrap();
        signals.handle().close();

        let result = signals.next().await;

        assert_eq!(result, None);
    });
}

#[test]
fn delayed() {
    let _lock = serial_test::lock();

    async fn get_signal(mut signals: Signals, recieved: Arc<AtomicBool>) {
        signals.next().await;
        recieved.store(true, Ordering::SeqCst);
    }

    async_io::block_on(async {
        let signals = Signals::new([SIGUSR1]).unwrap();
        let recieved = Arc::new(AtomicBool::new(false));

        future::zip(get_signal(signals, Arc::clone(&recieved)), async {
            Timer::after(Duration::from_millis(100)).await;
            assert!(!recieved.load(Ordering::SeqCst));

            raise(SIGUSR1).unwrap();
        })
        .await;
        assert!(recieved.load(Ordering::SeqCst));
    });
}
