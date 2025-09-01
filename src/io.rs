use crate::map_err_anyhow::MapErrAnyhow;
use anyhow::Result;
use anyhow::bail;
use std::ffi::{CString, c_void};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::Diagnostics::Debug as windbg;
use windows::Win32::System::ProcessStatus as winps;
use windows::Win32::System::Threading as winthr;
use windows::Win32::UI::Input::KeyboardAndMouse::{self as winkam, VIRTUAL_KEY};
use windows::Win32::UI::WindowsAndMessaging as winmsg;
use windows::{Win32::Foundation::HANDLE, core::PCSTR};

pub fn open_process(id: u32) -> Result<HANDLE> {
    unsafe { winthr::OpenProcess(winthr::PROCESS_ALL_ACCESS, false, id) }.map_err_anyhow()
}

pub fn read<T>(process: HANDLE, value: &mut T, address: u64) -> Result<()> {
    let address = address as *const c_void;
    let buffer_ptr = value as *mut T as *mut c_void;

    unsafe { windbg::ReadProcessMemory(process, address, buffer_ptr, size_of::<T>(), None) }
        .map_err_anyhow()
}

pub fn read_f32_be(process: HANDLE, address: u64) -> Result<f32> {
    let mut bytes: [u8; 4] = Default::default();
    read(process, &mut bytes, address)?;
    Ok(f32::from_be_bytes(bytes))
}

pub fn _write<T>(process: HANDLE, value: &T, address: u64) -> Result<()> {
    let address = address as *const c_void;
    let buffer_ptr = value as *const T as *const c_void;

    unsafe { windbg::WriteProcessMemory(process, address, buffer_ptr, size_of::<T>(), None) }
        .map_err_anyhow()
}

pub fn is_down(vkey: VIRTUAL_KEY) -> bool {
    unsafe { winkam::GetAsyncKeyState(vkey.0 as i32) }.cast_unsigned() >> 15 != 0
}

pub fn message_box<V1, V2>(msg: V1, title: V2) -> Result<()>
where
    V1: Into<Vec<u8>>,
    V2: Into<Vec<u8>>,
{
    let msg = CString::new(msg)?;
    let title = CString::new(title)?;

    unsafe {
        winmsg::MessageBoxA(
            None,
            PCSTR::from_raw(msg.as_bytes_with_nul().as_ptr()),
            PCSTR::from_raw(title.as_bytes_with_nul().as_ptr()),
            winmsg::MB_ICONINFORMATION,
        );
    }

    Ok(())
}

pub fn get_process(name: &str) -> Result<u32> {
    for process in enum_processes()? {
        if let Ok(obtained) = get_process_name(process)
            && obtained == name
        {
            return Ok(process);
        }
    }

    bail!("{name} was not found")
}

fn enum_processes() -> Result<Vec<u32>> {
    const PROCESSES: usize = 1024;

    let mut processes = vec![0; PROCESSES];
    let mut bytes_needed = 0;

    unsafe {
        winps::EnumProcesses(
            processes.as_mut_ptr(),
            (processes.len() * size_of::<u32>()) as u32,
            &mut bytes_needed,
        )?;
    }

    let len = bytes_needed as usize / size_of::<u32>();
    processes.truncate(len);

    Ok(processes)
}

fn get_process_name(id: u32) -> Result<String> {
    const NAME_BYTES: usize = 1024;

    let process = open_process(id)?;
    let mut module = HMODULE::default();
    let mut bytes_needed = 0;
    let mut name = vec![0; NAME_BYTES];

    unsafe {
        winps::EnumProcessModulesEx(
            process,
            &mut module,
            size_of_val(&module) as u32,
            &mut bytes_needed,
            winps::LIST_MODULES_ALL,
        )?;

        winps::GetModuleBaseNameA(process, Some(module), name.as_mut_slice());
        windows::Win32::Foundation::CloseHandle(process)?;
    }

    match name.iter().position(|byte| byte == &0) {
        None => bail!("no null found"),
        Some(pos) => name.truncate(pos + 1),
    }

    let name = CString::from_vec_with_nul(name)?;
    Ok(name.into_string()?)
}
