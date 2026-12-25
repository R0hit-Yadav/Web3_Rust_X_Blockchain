use merkle_tree::{Blake2bHasher, Hasher, MerkleTree, Sha256Hasher, Sha512Hasher};

fn leaves(n: usize) -> Vec<Vec<u8>> {
    (0..n).map(|i| format!("leaf {i}").into_bytes()).collect()
}

fn every_leaf_verifies<H: Hasher>() {
    for n in 1..=9 {
        let tree = MerkleTree::<H>::new(leaves(n));
        for i in 0..n {
            let ok = MerkleTree::<H>::verify_proof(tree.leaves[i].clone(), tree.get_proof(i), tree.get_root());
            assert!(ok, "leaf {i} of {n} should verify");
        }
    }
}

#[test]
fn valid_proofs_pass_for_every_hasher() {
    every_leaf_verifies::<Sha256Hasher>();
    every_leaf_verifies::<Sha512Hasher>();
    every_leaf_verifies::<Blake2bHasher>();
}

#[test]
fn forged_leaf_is_rejected() {
    for n in 1..=9 {
        let tree = MerkleTree::<Sha256Hasher>::new(leaves(n));
        for i in 0..n {
            assert!(!MerkleTree::<Sha256Hasher>::verify_proof(b"forged".to_vec(), tree.get_proof(i), tree.get_root()));
        }
    }
}

#[test]
fn proof_of_another_leaf_is_rejected() {
    let tree = MerkleTree::<Sha256Hasher>::new(leaves(7));
    assert!(!MerkleTree::<Sha256Hasher>::verify_proof(tree.leaves[0].clone(), tree.get_proof(4), tree.get_root()));
}

#[test]
fn broken_link_between_levels_is_rejected() {
    let tree = MerkleTree::<Sha256Hasher>::new(leaves(8));
    let mut proof = tree.get_proof(2);
    proof.remove(1);
    assert!(!MerkleTree::<Sha256Hasher>::verify_proof(tree.leaves[2].clone(), proof, tree.get_root()));
}
