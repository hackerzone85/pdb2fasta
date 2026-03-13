# pdb2fasta (Rust)

Fast **Rust implementation** of the classic
[**pdb2fasta.py**](https://github.com/kad-ecoli/python_scripts/blob/master/pdb2fasta.py) script by [**Chengxin Zhang**](https://github.com/kad-ecoli).

This tool converts **PDB structure files into FASTA sequences** by extracting protein chains from ATOM records.

Designed for **bioinformatics pipelines and large-scale structure processing**.

---

# Features

* ⚡ Fast Rust implementation
* 🧬 Extracts sequences from **ATOM records**
* 🔁 Supports **multi-chain PDB structures**
* 🔧 Handles **MSE → MET conversion**
* 📦 Supports **gzip-compressed PDB files (`.gz`)**
* 🧾 Multiple output formats:

  * **PDB format** (default)
  * **COFACTOR format**
* 🧹 Optional **duplicate sequence removal (`--unique`)**

---

# Installation

## 1️⃣ Install from source (recommended)

Requires Rust toolchain from Rust programming language.

Clone repository:

```bash
git clone https://github.com/hackerzone85/pdb2fasta
cd pdb2fasta
```

Build optimized binary:

```bash
cargo build --release
```

Binary will be located at:

```
target/release/pdb2fasta
```

Optional system install:

```bash
sudo cp target/release/pdb2fasta /usr/local/bin/
```

---

## 2️⃣ Direct binary usage

Download the latest binary from:

```
https://github.com/hackerzone85/pdb2fasta/releases
```

Example:

```bash
chmod +x pdb2fasta-linux-x86_64
./pdb2fasta-linux-x86_64 4W4O.pdb
```

---

# Usage

Basic usage:

```bash
pdb2fasta input.pdb
```

Example:

```bash
pdb2fasta 4W4O.pdb
```

Output:

```
>4W4O:A
PELLGGPSVFLFPPKPKDTLMISRTPEVTCVVVDVSHEDPEVKFNWYVDGVEVHNAKTKPREEQY...
```

---

# Examples

## Convert a single PDB

```bash
pdb2fasta protein.pdb
```

---

## Convert compressed PDB

```bash
pdb2fasta protein.pdb.gz
```

---

## Unique sequences only

```bash
pdb2fasta --unique protein.pdb
```

Removes duplicate chains with identical sequences.

---

## COFACTOR output mode

```bash
pdb2fasta --mode cofactor protein.pdb
```

---

# Command Line Options

| Option                | Description                                                                 |
| --------------------- | --------------------------------------------------------------------------- |
| `--permissive <VAL>`  | How to treat non-standard residues (MSE, ATOM, HETATM). Default: `MSE`      |
| `--outfmt <VAL>`      | Output format. Options: `PDB`, `COFACTOR`. Default: `PDB`                   |
| `--allowx`            | Allow unknown amino acids                                                   |
| `--seqres`            | Use SEQRES records                                                          |
| `--mol <VAL>`         | Molecule type. Options: `all`, `protein`, `rna`, `dna`. Default: `all`      |
| `--unique`            | Output only unique sequences                                                |
| `--mode cofactor`     | Use COFACTOR output format                                                  |
| `-h`, `--help`        | Show help message                                                           |

---

# Input Requirements

Input PDB files should contain:

* **ATOM records for protein residues**
* Standard amino acids
* Optional **MSE residues**

Example source: RCSB Protein Data Bank.

---

# Test Data

Example structures are included:

```
test_data/
 ├── 4KAQ.pdb
 └── 4W4O.pdb
```

Run tests:

```bash
cargo test
```

---

# Example Workflow

Convert many structures:

```bash
for pdb in *.pdb
do
    pdb2fasta "$pdb" >> sequences.fasta
done
```

---

# Performance

Rust implementation is significantly faster than the original Python script for large datasets.

Suitable for:

* structure databases
* docking pipelines
* protein sequence extraction

---

# License

MIT License

---

# Credits

Original Python script:

* **pdb2fasta.py**
* Author: Chengxin Zhang
* Repository: [https://github.com/kad-ecoli/python_scripts](https://github.com/kad-ecoli/python_scripts)

Rust implementation:

Mahendra Gaur

---

# Future Features

* mmCIF support
* directory batch processing
* parallel processing
* direct PDB download from RCSB

---

✅ This version will look **much more professional** and closer to README files of mature bioinformatics tools.

---

If you want, I can also show **3 small additions that instantly make the repo look like a professional open-source Rust project**:

* badges (build status, Rust version)
* install via `cargo install`
* automatic release binaries.

