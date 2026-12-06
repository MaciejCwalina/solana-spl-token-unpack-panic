use solana_program_pack::Pack;
use spl_token_2022_interface::state::{Account as T22Account, Mint as T22Mint, Multisig as T22Multisig};
use spl_token_interface::state::{Account as LegacyAccount, Mint as LegacyMint, Multisig as LegacyMultisig};

fn main() {
    let short_mint_bytes: Vec<u8> = vec![0x00; 81];
    let short_account_bytes: Vec<u8> = vec![0x00; 164];
    let short_multisig_bytes: Vec<u8> = vec![0x00; 354];

    // Guarded wrapper on identical input: returns Err, no crash.
    assert!(LegacyMint::unpack(&short_mint_bytes).is_err());
    println!("guarded unpack(81 bytes) -> Err OK");

    println!("calling LegacyMint::unpack_from_slice(81 bytes)...");
    let _ = LegacyMint::unpack_from_slice(&short_mint_bytes); // PANICS here
    println!("unreachable");
}
