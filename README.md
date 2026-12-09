# The Art of Multiprocessor Programming

Original notes for the second edition by Maurice Herlihy, Nir Shavit, Victor Luchangco, and Michael Spear (Morgan Kaufmann, released 2020, ©2021; print ISBN 9780124159501). The companion covers all 20 chapters and both appendices in order. The numbered exercise sections contain new exercises, not answers to the textbook’s exercises.

- [Start with the reading guide](chapters/00.md)
- [Edition and English chapter order](https://www.sciencedirect.com/book/9780124159501/the-art-of-multiprocessor-programming)
- [Elsevier edition record](https://shop.elsevier.com/books/the-art-of-multiprocessor-programming/herlihy/978-0-12-415950-1)
- [Detailed numbered contents, Chinese translation publisher](https://www.cmpedu.com/books/book/5605553.htm)

## Read locally

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open http://127.0.0.1:8000. The reader provides the ordered chapter and section indexes, full-text search, and highlighted source previews. It loads pinned browser libraries from CDNs, so the site reader needs internet access. The source Markdown and examples can also be opened directly.

## Run the labs

These programs need no language packages. Use Python 3.8 or later and a Rust compiler with scoped thread support (Rust 1.63 or later).

```sh
for lab in fifo_history mailbox; do
  python3 "examples/$lab.py"
  rustc --edition=2021 "examples/$lab.rs" -o "/tmp/multiprocessor-$lab"
  "/tmp/multiprocessor-$lab"
done
```

Each FIFO checker cross-checks 11,250 small complete histories against a brute-force permutation oracle. Each mailbox test transfers 1,000 values across real producer and consumer threads and checks close and drain behavior. The model does not check arbitrary incomplete histories or prove a production data structure correct. The mailbox test checks behavior, not scheduler fairness or speedup.

The MIT license applies to this repository's original material only.
