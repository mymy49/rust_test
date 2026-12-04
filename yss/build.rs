use std::{env, fs, path::Path};

fn main()
{
	println!("cargo:rerun-if-env-changed=YSS_MAX_THREAD");
	println!("cargo:rerun-if-env-changed=YSS_PSP_SIZE");
	println!("cargo:rerun-if-env-changed=YSS_MSP_SIZE");

	let max_thread = env::var("YSS_MAX_THREAD").unwrap_or_else(|_| "8".into());
	let psp_size   = env::var("YSS_PSP_SIZE").unwrap_or_else(|_| "2048".into());
	let msp_size   = env::var("YSS_MSP_SIZE").unwrap_or_else(|_| "2048".into());

	let out_dir = env::var("OUT_DIR").unwrap();
	let dest = Path::new(&out_dir).join("config.rs");
	let code = format!(
		"pub const YSS_MAX_THREAD: usize = {max_thread};\n\
		 pub const YSS_PSP_SIZE: u32 = {psp_size};\n\
		 pub const YSS_MSP_SIZE: u32 = {msp_size};\n"
	);
	fs::write(dest, code).unwrap();
}

