// Verification driver: exercises all six unpack_from_slice entry points on
// short input under catch_unwind, plus guarded wrappers as controls.
use solana_program_pack::Pack;
use spl_token_2022_interface::state::{
    Account as T22Account, Mint as T22Mint, Multisig as T22Multisig,
};
use spl_token_interface::state::{
    Account as LegacyAccount, Mint as LegacyMint, Multisig as LegacyMultisig,
};

fn check(name: &str, f: impl FnOnce() + std::panic::UnwindSafe) -> i32 {
    let r = std::panic::catch_unwind(f);
    match r {
        Ok(()) => {
            println!("{name}: NO PANIC");
            0
        }
        Err(_) => {
            println!("{name}: PANIC");
            1
        }
    }
}

fn main() {
    let mint = vec![0u8; 81]; // Mint::LEN - 1
    let acct = vec![0u8; 164]; // Account::LEN - 1
    let multi = vec![0u8; 354]; // Multisig::LEN - 1

    let mut panicked: i32 = 0;
    panicked += check("LegacyMint::unpack_from_slice(81)", || {
        let _ = LegacyMint::unpack_from_slice(&mint);
    });
    panicked += check("LegacyAccount::unpack_from_slice(164)", || {
        let _ = LegacyAccount::unpack_from_slice(&acct);
    });
    panicked += check("LegacyMultisig::unpack_from_slice(354)", || {
        let _ = LegacyMultisig::unpack_from_slice(&multi);
    });
    panicked += check("T22Mint::unpack_from_slice(81)", || {
        let _ = <T22Mint as Pack>::unpack_from_slice(&mint);
    });
    panicked += check("T22Account::unpack_from_slice(164)", || {
        let _ = <T22Account as Pack>::unpack_from_slice(&acct);
    });
    panicked += check("T22Multisig::unpack_from_slice(354)", || {
        let _ = <T22Multisig as Pack>::unpack_from_slice(&multi);
    });

    // Controls: guarded wrappers must NOT panic on the same input.
    assert!(LegacyMint::unpack(&mint).is_err());
    println!("control LegacyMint::unpack(81) -> Err OK");
    assert!(LegacyAccount::unpack(&acct).is_err());
    println!("control LegacyAccount::unpack(164) -> Err OK");

    // Oversized input control: array_ref![src, 0, LEN] is a valid range on a
    // longer slice, so no panic; Ok/Err depends on field validation, not length.
    let long_mint = vec![0u8; 83];
    let r = std::panic::catch_unwind(|| LegacyMint::unpack_from_slice(&long_mint));
    let ok = r.map(|v| v.is_ok());
    println!("control LegacyMint::unpack_from_slice(83, oversized): no panic, is_ok={ok:?}");
    assert!(ok.expect("oversized input must not panic"));

    println!("SUMMARY: {panicked}/6 raw entry points panicked; guarded paths clean");
    assert_eq!(panicked, 6);
}
