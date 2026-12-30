//! Finds the new version of the client when GitHub has one, and puts it in the place of this one.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

use anyhow::{Context, Result, ensure};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
};
use windows::core::{HSTRING, w};

use crate::connection::{MAX_REDIRECTS, agent};
use crate::settings::BUILT_IN_SERVER;
use crate::{Event, Events};

pub const LATEST: &str = "https://github.com/adrielfig/Sasco/releases/latest";

pub struct Update {
    pub version: String,
    file: PathBuf,
}

pub fn check(events: Events) {
    thread::spawn(move || {
        if let Ok(old) = old_file() {
            let _ = fs::remove_file(old); // of the last update
        }
        // Without internet there is nothing to offer.
        if let Ok(Some(update)) = find() {
            events.send(Event::NewVersion(update));
        }
    });
}

fn find() -> Result<Option<Update>> {
    if latest_tag()? == concat!("v", env!("CARGO_PKG_VERSION")) {
        return Ok(None);
    }
    // A client built with the address of a server only gets updates from there, because the one of
    // GitHub may have another address. That file may take a while to be newer.
    let site = match BUILT_IN_SERVER {
        Some(server) => format!("https://{server}"),
        None => format!("{LATEST}/download"),
    };
    let mut answer = agent(MAX_REDIRECTS).get(format!("{site}/sasco-client.exe")).call()?;
    ensure!(answer.status().is_success(), "there is no client to download");
    let file = std::env::temp_dir().join("sasco-client-new.exe");
    std::io::copy(&mut answer.body_mut().as_reader(), &mut fs::File::create(&file)?)?;

    let version = version_of(&file)?;
    let mine = env!("CARGO_PKG_VERSION").split('.').map(|part| part.parse().unwrap_or(0));
    let newer = version.iter().copied().gt(mine);
    let version = version.map(|part| part.to_string()).join(".");
    Ok(newer.then_some(Update { version, file }))
}

/// GitHub answers with a redirect to the page of the latest release, which ends with its tag.
fn latest_tag() -> Result<String> {
    let answer = agent(0).head(LATEST).call()?;
    let page = answer.headers().get("location").context("GitHub did not tell the release")?;
    Ok(page.to_str()?.rsplit('/').next().unwrap_or_default().to_string())
}

fn version_of(program: &Path) -> Result<[u32; 3]> {
    let path = HSTRING::from(program);
    unsafe {
        let mut data = vec![0u8; GetFileVersionInfoSizeW(&path, None) as usize];
        GetFileVersionInfoW(&path, None, data.len() as u32, data.as_mut_ptr().cast())?;
        let (mut info, mut size) = (std::ptr::null_mut(), 0);
        ensure!(
            VerQueryValueW(data.as_ptr().cast(), w!("\\"), &mut info, &mut size).as_bool(),
            "the file has no version"
        );
        let info = info.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        let (high, low) = (info.dwFileVersionMS, info.dwFileVersionLS);
        Ok([high >> 16, high & 0xffff, low >> 16])
    }
}

impl Update {
    /// Opens the new version. This one has to close then.
    pub fn install(&self) -> Result<()> {
        let program = std::env::current_exe()?;
        // Windows does not let a program that is open be changed, but lets it have another name.
        let old = old_file()?;
        fs::rename(&program, &old)?;
        if let Err(error) = fs::copy(&self.file, &program) {
            fs::rename(&old, &program)?;
            return Err(error.into());
        }
        Command::new(&program).spawn()?;
        Ok(())
    }
}

fn old_file() -> Result<PathBuf> {
    Ok(std::env::current_exe()?.with_extension("old"))
}
