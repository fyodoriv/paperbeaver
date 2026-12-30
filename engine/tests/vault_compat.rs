//! Files sealed by the build on aes-gcm 0.10 and getrandom 0.2 still open: the owner's
//! sealed files must survive a library update.
use paperbeaver::paperwork::vault;

#[test]
fn opens_files_sealed_on_aes_gcm_0_10() {
    // Key 07.., plain: 17 synthetic bytes (more than one AES block).
    let plain: Vec<u8> = (0..17u32).map(|i| (i * 31 + 7) as u8).collect();
    for (purpose, hex) in [
        (
            "state",
            "53515631d1ee91f7238743589b9a9198f083ae5602fc9f5a20f96482778842f1e928a6c268d8f9ac02265dcb0fd1abf189",
        ),
        (
            "draft",
            "535156315be26be15b5962279a0adfbaa2e2c675ad937029a61187657842ea34291971fdfdc78ec6e8fb4dddad08c3f4c0",
        ),
    ] {
        let blob: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        assert_eq!(vault::open(&[7u8; 32], &blob, purpose).unwrap(), plain);
    }
}
