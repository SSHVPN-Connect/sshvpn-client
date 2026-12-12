use std::{
    fs, io,
    os::fd::AsRawFd,
    process::{Child, Command},
};
pub mod credentials;
pub mod network;
pub use network::awg;
pub use network::vpn;
pub trait CommandExt {
    fn creation_flags(&mut self, flags: u32) -> &mut Self;
}
impl CommandExt for Command {
    fn creation_flags(&mut self, _: u32) -> &mut Self {
        self
    }
}
pub fn claim() -> io::Result<Option<fs::File>> {
    let f = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(crate::Profiles::directory()?.join("client.lock"))?;
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
        return Ok(Some(f));
    }
    let e = io::Error::last_os_error();
    if e.kind() == io::ErrorKind::WouldBlock {
        Ok(None)
    } else {
        Err(e)
    }
}
pub mod tunnel_job {
    use super::*;
    use std::ops::{Deref, DerefMut};
    pub struct TunnelJob;
    pub struct ManagedChild(Option<Child>);
    impl Deref for ManagedChild {
        type Target = Child;
        fn deref(&self) -> &Child {
            self.0.as_ref().unwrap()
        }
    }
    impl DerefMut for ManagedChild {
        fn deref_mut(&mut self) -> &mut Child {
            self.0.as_mut().unwrap()
        }
    }
    impl ManagedChild {
        pub fn wait_with_output(mut self) -> io::Result<std::process::Output> {
            self.0.take().unwrap().wait_with_output()
        }
    }
    impl Drop for ManagedChild {
        fn drop(&mut self) {
            if let Some(proc) = self.0.as_mut() {
                let _ = proc.kill();
                let _ = proc.wait();
            }
        }
    }
    impl TunnelJob {
        pub fn new() -> io::Result<Self> {
            Ok(Self)
        }
        pub fn spawn(&self, cmd: &mut Command) -> io::Result<ManagedChild> {
            cmd.spawn().map(|p| ManagedChild(Some(p)))
        }
    }
}
