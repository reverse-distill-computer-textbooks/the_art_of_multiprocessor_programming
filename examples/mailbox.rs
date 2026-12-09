//! One slot, no busy waiting, and an explicit close-and-drain policy.
use std::sync::{Condvar, Mutex};
#[derive(Default)]
struct Mailbox {
    state: Mutex<(Option<usize>, bool)>,
    changed: Condvar,
}
impl Mailbox {
    fn put(&self, item: usize) -> bool {
        let state = self.state.lock().unwrap();
        let mut state = self.changed.wait_while(state, |s| s.0.is_some() && !s.1).unwrap();
        if state.1 { return false; }
        state.0 = Some(item);
        self.changed.notify_all();
        true
    }
    fn get(&self) -> Option<usize> {
        let state = self.state.lock().unwrap();
        let mut state = self.changed.wait_while(state, |s| s.0.is_none() && !s.1).unwrap();
        let item = state.0.take();
        self.changed.notify_all();
        item
    }
    fn close(&self) {
        let mut state = self.state.lock().unwrap();
        state.1 = true;
        self.changed.notify_all();
    }
}

fn main() {
    let box_ = Mailbox::default();
    std::thread::scope(|s| {
        let receive = s.spawn(|| {
            let mut out = Vec::new();
            while let Some(x) = box_.get() { out.push(x); }
            out
        });
        let send = s.spawn(|| {
            for i in 0..1000 { assert!(box_.put(i)); }
            box_.close();
        });
        send.join().unwrap();
        assert_eq!(receive.join().unwrap(), (0..1000).collect::<Vec<_>>());
    });
    assert_eq!(box_.get(), None);
    assert!(!box_.put(9999));

    let last = Mailbox::default();
    assert!(last.put(48));
    last.close();
    assert!(!last.put(49));
    assert_eq!(last.get(), Some(48));
    assert_eq!(last.get(), None);
    println!("1000 FIFO deliveries; drained close, rejected writes and end-of-stream checked");
}
