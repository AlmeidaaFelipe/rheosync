//! Acesso mínimo ao registro, sempre em HKEY_CURRENT_USER.

use windows::{
    core::{HSTRING, PCWSTR},
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
        System::Registry::{
            RegDeleteTreeW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_DWORD,
            RRF_RT_REG_SZ,
        },
    },
};

pub fn read_dword(key: &str, name: &str) -> Option<u32> {
    let mut value = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: buffer e tamanho apontam para um u32 válido durante a chamada.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut size),
        )
    };
    (status == ERROR_SUCCESS).then_some(value)
}

pub fn read_string(key: &str, name: &str) -> Option<String> {
    let mut buf = [0u16; 2048];
    let mut size = std::mem::size_of_val(&buf) as u32;
    // SAFETY: `size` é o tamanho em bytes de `buf`; a API não escreve além dele.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// Cria a chave se preciso. `name = ""` grava o valor padrão.
pub fn write_string(key: &str, name: &str, value: &str) -> Result<(), String> {
    let data: Vec<u16> = value.encode_utf16().chain([0]).collect();
    let name = HSTRING::from(name);
    let name_ptr = if name.is_empty() { PCWSTR::null() } else { PCWSTR(name.as_ptr()) };
    // SAFETY: `data` vive durante a chamada e o tamanho é o dele em bytes.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            name_ptr,
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        )
    };
    status.ok().map_err(|e| e.to_string())
}

pub fn delete_tree(key: &str) -> Result<(), String> {
    // SAFETY: chamada sem ponteiros próprios; HSTRING é válida durante ela.
    let status = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(key)) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    status.ok().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_reads_and_deletes_a_test_key() {
        let key = r"Software\RheosyncTest\winreg";
        write_string(key, "", "default").unwrap();
        write_string(key, "Name", "a \"b\" ç").unwrap();
        assert_eq!(read_string(key, "").as_deref(), Some("default"));
        assert_eq!(read_string(key, "Name").as_deref(), Some("a \"b\" ç"));
        assert_eq!(read_dword(key, "Name"), None);
        delete_tree(r"Software\RheosyncTest").unwrap();
        assert_eq!(read_string(key, "Name"), None);
        delete_tree(r"Software\RheosyncTest").unwrap();
    }
}
