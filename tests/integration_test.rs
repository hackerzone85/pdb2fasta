use std::process::Command;

#[test]
fn test_pdb2fasta_conversion() {
    let output = Command::new("cargo")
        .args(["run", "--", "test_data/4W4O.pdb"])
        .output()
        .expect("failed to run pdb2fasta");

    assert!(output.status.success());

    let fasta = String::from_utf8_lossy(&output.stdout);

    assert!(fasta.contains(">"));
}
