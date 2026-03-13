# pdb2fasta (Rust)

Rust implementation of the classic [**pdb2fasta.py**](https://github.com/kad-ecoli/python_scripts/blob/master/pdb2fasta.py) script by [**Chengxin Zhang**](https://github.com/kad-ecoli).

This tool converts **PDB structure files into FASTA sequences**.

---

## Features

- Fast Rust implementation
- Supports:
  - ATOM records
  - MSE residues
  - multi-chain PDB
  - gzip compressed PDB files
- Multiple output modes:
  - PDB (default)
  - COFACTOR

---

## Installation

Clone repository:

```bash
git clone https://github.com/hackerzone85/pdb2fasta
cd pdb2fasta
