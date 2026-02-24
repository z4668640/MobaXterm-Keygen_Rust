use std::io::Write;
use std::error::Error;
use zip::write::FileOptions;

// ------------------------------------------------------------
// Custom Base64 (variant) tables and functions
// ------------------------------------------------------------
const VARIANT_BASE64_TABLE: &[u8; 65] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";

fn variant_base64_encode(bs: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let len = bs.len();
    let blocks = len / 3;
    let remainder = len % 3;

    for i in 0..blocks {
        let chunk = &bs[i * 3..i * 3 + 3];
        let coding_int = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], 0]);
        result.push(VARIANT_BASE64_TABLE[(coding_int & 0x3F) as usize]);
        result.push(VARIANT_BASE64_TABLE[((coding_int >> 6) & 0x3F) as usize]);
        result.push(VARIANT_BASE64_TABLE[((coding_int >> 12) & 0x3F) as usize]);
        result.push(VARIANT_BASE64_TABLE[((coding_int >> 18) & 0x3F) as usize]);
    }

    if remainder == 1 {
        let chunk = &bs[blocks * 3..];
        let coding_int = u32::from_le_bytes([chunk[0], 0, 0, 0]);
        result.push(VARIANT_BASE64_TABLE[(coding_int & 0x3F) as usize]);
        result.push(VARIANT_BASE64_TABLE[((coding_int >> 6) & 0x3F) as usize]);
    } else if remainder == 2 {
        let chunk = &bs[blocks * 3..];
        let coding_int = u32::from_le_bytes([chunk[0], chunk[1], 0, 0]);
        result.push(VARIANT_BASE64_TABLE[(coding_int & 0x3F) as usize]);
        result.push(VARIANT_BASE64_TABLE[((coding_int >> 6) & 0x3F) as usize]);
        result.push(VARIANT_BASE64_TABLE[((coding_int >> 12) & 0x3F) as usize]);
    }

    result
}

#[allow(dead_code)]
fn variant_base64_decode(s: &str) -> Vec<u8> {
    // Build reverse lookup table (ASCII bytes -> 6‑bit value)
    let mut reverse = [0u8; 128];
    for (i, &c) in VARIANT_BASE64_TABLE.iter().enumerate() {
        reverse[c as usize] = i as u8;
    }

    let bytes = s.as_bytes();
    let len = bytes.len();
    if len % 4 != 0 && len % 4 != 2 && len % 4 != 3 {
        panic!("Invalid encoding length");
    }
    let blocks = len / 4;
    let remainder = len % 4;
    let mut result = Vec::new();

    for i in 0..blocks {
        let a = reverse[bytes[4 * i] as usize] as u32;
        let b = reverse[bytes[4 * i + 1] as usize] as u32;
        let c = reverse[bytes[4 * i + 2] as usize] as u32;
        let d = reverse[bytes[4 * i + 3] as usize] as u32;
        let block = a | (b << 6) | (c << 12) | (d << 18);
        result.extend_from_slice(&block.to_le_bytes()[0..3]); // take low 3 bytes
    }

    if remainder == 2 {
        let a = reverse[bytes[4 * blocks] as usize] as u32;
        let b = reverse[bytes[4 * blocks + 1] as usize] as u32;
        let block = a | (b << 6);
        result.push((block & 0xFF) as u8);
    } else if remainder == 3 {
        let a = reverse[bytes[4 * blocks] as usize] as u32;
        let b = reverse[bytes[4 * blocks + 1] as usize] as u32;
        let c = reverse[bytes[4 * blocks + 2] as usize] as u32;
        let block = a | (b << 6) | (c << 12);
        result.extend_from_slice(&block.to_le_bytes()[0..2]); // take low 2 bytes
    }

    result
}

// ------------------------------------------------------------
// Encryption / decryption (simple stream cipher)
// ------------------------------------------------------------
fn encrypt_bytes(key: u32, bs: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(bs.len());
    let mut k = key;
    for &b in bs {
        let xor_byte = ((k >> 8) & 0xFF) as u8;
        let out = b ^ xor_byte;
        result.push(out);
        k = (out as u32) & k | 0x482D;
    }
    result
}

#[allow(dead_code)]
fn decrypt_bytes(key: u32, bs: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(bs.len());
    let mut k = key;
    for &b in bs {
        let xor_byte = ((k >> 8) & 0xFF) as u8;
        let out = b ^ xor_byte;
        result.push(out);
        k = b as u32 & k | 0x482D;
    }
    result
}

// ------------------------------------------------------------
// License type enumeration
// ------------------------------------------------------------
#[allow(dead_code)]
#[repr(u32)]
enum LicenseType {
    Professional = 1,
    Educational = 3,
    Personal = 4,
}

// ------------------------------------------------------------
// License generation (core logic)
// ------------------------------------------------------------
fn generate_license(
    license_type: LicenseType,
    count: u32,
    user_name: &str,
    major_version: u32,
    minor_version: u32,
) -> Result<(), Box<dyn Error>> {
    let license_string = format!(
        "{type}#{name}|{maj1}{min1}#{count}#{maj2}3{min2}6{min3}#{zero1}#{zero2}#{zero3}#",
        type = license_type as u32,
        name = user_name,
        maj1 = major_version,
        min1 = minor_version,
        count = count,
        maj2 = major_version,
        min2 = minor_version,
        min3 = minor_version,
        zero1 = 0,
        zero2 = 0,
        zero3 = 0,
    );

    // Encrypt with fixed key 0x787
    let encrypted = encrypt_bytes(0x787, license_string.as_bytes());

    // Apply custom Base64 encoding
    let encoded = variant_base64_encode(&encrypted);
    let encoded_str = String::from_utf8(encoded)?;

    // Write the encoded string into Pro.key inside a ZIP archive
    let file = std::fs::File::create("Custom.mxtpro")?;
    let mut zip = zip::ZipWriter::new(file);
    let options = FileOptions::default();
    zip.start_file("Pro.key", options)?;
    zip.write_all(encoded_str.as_bytes())?;
    zip.finish()?;

    Ok(())
}

// ------------------------------------------------------------
// Command line entry point
// ------------------------------------------------------------
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 {
        eprintln!("Usage: {} -n <username> -v <version>", args[0]);
        std::process::exit(1);
    }

    let mut username = None;
    let mut version = None;

    for i in 1..args.len() {
        if args[i] == "-n" || args[i] == "--username" {
            if i + 1 < args.len() {
                username = Some(args[i + 1].clone());
            }
        } else if args[i] == "-v" || args[i] == "--version" {
            if i + 1 < args.len() {
                version = Some(args[i + 1].clone());
            }
        }
    }

    let username = username.ok_or("Username not provided")?;
    let version = version.ok_or("Version not provided")?;

    let (major, minor) = version
        .split_once('.')
        .ok_or("Invalid version format (use e.g. 10.9)")?;
    let major: u32 = major.parse()?;
    let minor: u32 = minor.parse()?;

    generate_license(LicenseType::Professional, 1, &username, major, minor)?;

    println!("[*] Success!");
    println!(
        "[*] File generated: {}",
        std::env::current_dir()?.join("Custom.mxtpro").display()
    );
    println!("[*] Please move or copy the newly-generated file to MobaXterm's installation path.");

    Ok(())
}