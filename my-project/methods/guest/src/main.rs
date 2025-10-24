use risc0_zkvm::guest::env;
use sha2::{Digest, Sha256};


fn main() {
    // TODO: Implement your guest code here

    // read the input
    let input_msg: Vec<u8> = env::read();
    let digest: [u8; 32] = Sha256::digest(&input_msg).into();
    
    eprintln!("Digest value in hex: ");

    for byte in &digest {
        eprint!("{:02x}", byte);
    }
    eprintln!();

    // TODO: do something with the input

    // write public output to the journal
    env::commit(&digest);
}
