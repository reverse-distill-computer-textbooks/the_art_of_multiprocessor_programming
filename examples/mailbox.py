"""A closable one-slot mailbox using a predicate and a condition variable."""
from threading import Condition, Thread

class Mailbox:
    def __init__(self):
        self.changed = Condition()
        self.slot = None
        self.closed = False

    def put(self, item: int) -> bool:
        if item is None:
            raise ValueError("None is reserved")
        with self.changed:
            self.changed.wait_for(lambda: self.slot is None or self.closed)
            if self.closed:
                return False
            self.slot = item
            self.changed.notify_all()
            return True

    def get(self):
        with self.changed:
            self.changed.wait_for(lambda: self.slot is not None or self.closed)
            item, self.slot = self.slot, None
            self.changed.notify_all()
            return item

    def close(self):
        with self.changed:
            self.closed = True
            self.changed.notify_all()


if __name__ == "__main__":
    box = Mailbox()
    receipts, sent = [], []
    def produce():
        sent.extend(box.put(i) for i in range(1000))
        box.close()
    def consume():
        while (item := box.get()) is not None:
            receipts.append(item)
    threads = [Thread(target=consume), Thread(target=produce)]
    for t in threads: t.start()
    for t in threads: t.join()
    assert all(sent) and receipts == list(range(1000))
    assert box.get() is None and not box.put(9999)

    last = Mailbox()
    assert last.put(48)
    last.close()
    assert not last.put(49) and last.get() == 48 and last.get() is None
    print("1000 FIFO deliveries; drained close, rejected writes and end-of-stream checked")
