use pymem::{Pymem, protection, allocation};
use std::io::BufRead;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct shared_memory {
    pub enabled: bool,
    pub old: usize,
    pub time: f64,
}

const SET_MINUTES_AFTER_MIDNIGHT: usize = 0x86cee70;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bin = include_bytes!("../setminutesaftermidnight.bin");

    let pm: Pymem = Pymem::open_process_from_name("RobloxPlayerBeta.exe")?;
   
    let base: usize = pm.base_address()?;
    println!("base: {:#X}", base);

    let shlwapi = pm.module("shlwapi.dll")?; // the goat
    println!("shlwapi: {:#X}", shlwapi.base);

    let smam = pm.read_ptr(base + SET_MINUTES_AFTER_MIDNIGHT)?;

    let sm: shared_memory = shared_memory {
        enabled: true,
        old: smam - 0x67,
        time: 0.0,
    };

    let bytes: &[u8] = unsafe{ std::slice::from_raw_parts(&sm as *const shared_memory as *const u8, std::mem::size_of::<shared_memory>()) };
    let sm_addr = pm.allocate_ex(bytes.len(), allocation::MEM_COMMIT | allocation::MEM_RESERVE, protection::PAGE_READWRITE)?;
    pm.write_bytes(sm_addr, bytes)?;

    println!("shared memory: {:#?}", &sm);

    let mut shell: Vec<u8> = bin.to_vec();
    if let Some(pos) = shell.windows(8).position(|w: &[u8]| w == 0x1151721933u64.to_le_bytes()) {
        shell[pos..pos + 8].copy_from_slice(&(sm_addr as u64).to_le_bytes());
    }

    pm.suspend_thread(pm.main_thread_id()?)?;
    pm.with_protection(shlwapi.base + 0x1000, shell.len(), protection::PAGE_EXECUTE_READWRITE, |_| {
        return pm.write_bytes(shlwapi.base + 0x1000, &shell);
    })?;
    pm.resume_thread(pm.main_thread_id()?)?;

    println!("shell: {:#X}", shlwapi.base + 0x1000);

    pm.write_ptr(base + SET_MINUTES_AFTER_MIDNIGHT, shlwapi.base + 0x1000)?;

    let mut stdin = std::io::stdin().lock();
    let mut line = String::new();
    loop {
        line.clear();
        if stdin.read_line(&mut line)? == 0 {
            break;
        }

        let text = line.trim();
        if text.is_empty() {
            break;
        }

        if text.trim().eq_ignore_ascii_case("exit") {
            break;
        }

        match text.parse::<f64>() {
            Ok(minutes) => {
                let mut shared: shared_memory = unsafe { std::ptr::read_unaligned(pm.read_bytes(sm_addr, std::mem::size_of::<shared_memory>()).map_err(|e| format!("{:?}", e))?.as_ptr() as *const shared_memory) };
                shared.time = minutes;
                pm.write_bytes(sm_addr, unsafe{ std::slice::from_raw_parts(&shared as *const shared_memory as *const u8, std::mem::size_of::<shared_memory>()) })?;
            }
            Err(_) => println!("NAN"),
        }
    }

    pm.write_bool(sm_addr, false)?;
    pm.write_ptr(base + SET_MINUTES_AFTER_MIDNIGHT, smam)?;

    return Ok(());
}
