use clap::Parser;
use flate2::read::GzDecoder;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Parser, Debug)]
#[command(name = "pdb2fasta")]
#[command(about = "Convert PDB structure files to FASTA sequences")]
struct Args {
    /// Input PDB file(s)
    #[arg(required = true)]
    pdb_files: Vec<String>,

    /// How to treat non-standard residues (MSE, ATOM, HETATM)
    #[arg(long, default_value = "MSE")]
    permissive: String,

    /// Output format (PDB or COFACTOR)
    #[arg(long, default_value = "PDB")]
    outfmt: String,

    /// Allow unknown amino acids
    #[arg(long, default_value_t = true)]
    allowx: bool,

    /// Use SEQRES records
    #[arg(long, default_value_t = false)]
    seqres: bool,

    /// Molecule type (all, protein, rna, dna)
    #[arg(long, default_value = "all")]
    mol: String,

    /// Output only unique sequences
    #[arg(long, default_value_t = false)]
    unique: bool,
}

fn aa_mapping() -> HashMap<&'static str, char> {
    let mut map = HashMap::new();

    map.insert("ALA", 'A');
    map.insert("VAL", 'V');
    map.insert("PHE", 'F');
    map.insert("PRO", 'P');
    map.insert("MET", 'M');
    map.insert("ILE", 'I');
    map.insert("LEU", 'L');
    map.insert("ASP", 'D');
    map.insert("GLU", 'E');
    map.insert("LYS", 'K');
    map.insert("ARG", 'R');
    map.insert("SER", 'S');
    map.insert("THR", 'T');
    map.insert("TYR", 'Y');
    map.insert("HIS", 'H');
    map.insert("CYS", 'C');
    map.insert("ASN", 'N');
    map.insert("GLN", 'Q');
    map.insert("TRP", 'W');
    map.insert("GLY", 'G');

    map.insert("MSE", 'M');

    map
}

fn read_file(path: &str) -> std::io::Result<String> {
    if path.ends_with(".gz") {
        let file = File::open(path)?;
        let mut decoder = GzDecoder::new(file);
        let mut contents = String::new();
        decoder.read_to_string(&mut contents)?;
        Ok(contents)
    } else {
        std::fs::read_to_string(path)
    }
}

fn pdbtxt_to_seq(
    txt: &str,
    infile: &str,
    permissive: &str,
    allowx: bool,
    mol: &str,
) -> (Vec<String>, Vec<String>) {
    let aa_map = aa_mapping();

    let mut chain_dict: HashMap<String, Vec<(String, char)>> = HashMap::new();
    let mut chain_order: Vec<String> = Vec::new();

    for line in txt.lines() {
        let mut l = line.to_string();
        while l.len() < 80 {
            l.push(' ');
        }

        let atom_type = &l[12..16];

        if mol == "protein" && atom_type != " CA " {
            continue;
        }

        if mol == "all" && atom_type != " CA " && atom_type != " C3'" {
            continue;
        }

        if &l[16..17] != " " && &l[16..17] != "A" {
            continue;
        }

        let record = &l[0..6];
        let residue = &l[17..20];

        if permissive == "ATOM" && record != "ATOM  " {
            continue;
        }

        if permissive == "MSE" && !(record == "ATOM  " || (record == "HETATM" && residue == "MSE"))
        {
            continue;
        }

        let chain = l[21..22].replace(' ', "_");
        let resnum = l[22..27].trim().to_string();

        let aa = aa_map.get(residue).copied().unwrap_or('X');

        if !allowx && aa == 'X' {
            continue;
        }

        let residue_tuple = (resnum, aa);

        if !chain_dict.contains_key(&chain) {
            chain_dict.insert(chain.clone(), Vec::new());
            chain_order.push(chain.clone());
        }

        let entry = chain_dict.get_mut(&chain).unwrap();

        if !entry.contains(&residue_tuple) {
            entry.push(residue_tuple);
        }
    }

    let mut headers = Vec::new();
    let mut sequences = Vec::new();

    let pdbid = Path::new(infile)
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .to_string();

    for chain in chain_order {
        let residues = &chain_dict[&chain];

        let seq: String = residues.iter().map(|(_, aa)| *aa).collect();

        headers.push(format!("{}:{}", pdbid, chain));
        sequences.push(seq);
    }

    (headers, sequences)
}

fn pdb2fasta(
    infile: &str,
    permissive: &str,
    outfmt: &str,
    allowx: bool,
    mol: &str,
    unique: bool,
) -> std::io::Result<String> {
    let txt = read_file(infile)?;

    let (headers, seqs) = pdbtxt_to_seq(&txt, infile, permissive, allowx, mol);

    let mut fasta = String::new();
    let mut seen: HashSet<String> = HashSet::new();

    if outfmt == "COFACTOR" {
        let sequence: String = if unique {
            let mut uniq = Vec::new();
            for s in seqs {
                if seen.insert(s.clone()) {
                    uniq.push(s);
                }
            }
            uniq.join("")
        } else {
            seqs.join("")
        };

        let header = format!("{}\t{}", infile, sequence.len());
        return Ok(format!(">{}\n{}\n", header, sequence));
    }

    for (h, s) in headers.iter().zip(seqs.iter()) {
        if unique && !seen.insert(s.clone()) {
            continue;
        }

        fasta.push_str(&format!(">{}\n{}\n", h, s));
    }

    Ok(fasta)
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();

    for pdb in args.pdb_files {
        let output = pdb2fasta(
            &pdb,
            &args.permissive,
            &args.outfmt,
            args.allowx,
            &args.mol,
            args.unique,
        )?;

        print!("{}", output);
    }

    Ok(())
}
