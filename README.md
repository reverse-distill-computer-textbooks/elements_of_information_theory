# Elements of Information Theory: study companion

Independent college-level notes for Thomas M. Cover and Joy A. Thomas, *Elements of Information Theory*, 1991 first edition (Wiley, print ISBN 9780471062592). The notes follow all 16 chapters and 126 numbered sections listed in the first-edition table of contents, plus nested notes where useful. Wiley’s online date is 2001 for the digitized first edition, not the 2006 revision. Section labels, explanations, examples and answered study checks are original.

## Read or search

Run `python3 -m http.server 8000` at the repository root and open [the local reader](http://localhost:8000). The reader uses pinned CDN assets. The Markdown pages also work directly in GitHub. No public Pages deployment is assumed.

## Python and Rust lab: Huffman codes

```sh
python3 examples/python/huffman.py
cargo test --manifest-path examples/rust/Cargo.toml -- --nocapture
cargo run --manifest-path examples/rust/Cargo.toml
```

The lab in [chapter 5](chapters/05.md) assigns prefix-free codewords for two to five symbols with positive counts. Merging the two lightest items minimizes the weighted path length. The small independent oracle tries every pair merge, charging each merged weight exactly once; every full binary tree can be constructed by leaf-to-root merges. With fixed counts, test both the entropy bound and the actual round trip. Each language checks all 1,360 ordered weight vectors in the chosen grid. The model represents bits as strings and does not include the cost of sending a codebook, symbol counts or framing.

## Sources

- [1991 first edition at Wiley Online Library](https://doi.org/10.1002/0471200611)
- [Wiley first-edition contents, typeset source scan](https://djvu.online/file/BHWTNwrjWY0GV)

Read alongside the textbook for proofs, author exercises, and historical notes. This independent repository does not reproduce those materials or the book's figures.

## Chapter index

- [01 · Introduction and Preview](chapters/01.md)
- [02 · Entropy, Relative Entropy and Mutual Information](chapters/02.md)
- [03 · The Asymptotic Equipartition Property](chapters/03.md)
- [04 · Entropy Rates of a Stochastic Process](chapters/04.md)
- [05 · Data Compression](chapters/05.md)
- [06 · Gambling and Data Compression](chapters/06.md)
- [07 · Kolmogorov Complexity](chapters/07.md)
- [08 · Channel Capacity](chapters/08.md)
- [09 · Differential Entropy](chapters/09.md)
- [10 · The Gaussian Channel](chapters/10.md)
- [11 · Maximum Entropy and Spectral Estimation](chapters/11.md)
- [12 · Information Theory and Statistics](chapters/12.md)
- [13 · Rate Distortion Theory](chapters/13.md)
- [14 · Network Information Theory](chapters/14.md)
- [15 · Information Theory and the Stock Market](chapters/15.md)
- [16 · Inequalities in Information Theory](chapters/16.md)
