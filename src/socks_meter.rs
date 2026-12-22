//! Local SOCKS transport. Count successful writes, including the SOCKS handshake.
//! No payloads are parsed or retained.
use std::{
    io,
    net::{Ipv4Addr, SocketAddrV4, TcpListener},
    pin::Pin,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    task::{Context, Poll},
    thread,
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpStream,
    sync::oneshot,
};

#[derive(Clone, Default)]
pub(crate) struct Counts(Arc<[AtomicU64; 2]>);
impl Counts {
    pub fn bytes(&self) -> [u64; 2] {
        self.0.each_ref().map(|n| n.load(Ordering::Relaxed))
    }
}

struct Stream<'a>(TcpStream, &'a AtomicU64);
impl AsyncRead for Stream<'_> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_read(cx, buf)
    }
}
impl AsyncWrite for Stream<'_> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let result = Pin::new(&mut self.0).poll_write(cx, buf);
        if let Poll::Ready(Ok(n)) = result {
            self.1.fetch_add(n as u64, Ordering::Relaxed);
        }
        result
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}

pub(crate) struct Relay {
    pub backend: SocketAddrV4,
    pub counts: Counts,
    listener: Option<TcpListener>,
    worker: Option<(oneshot::Sender<()>, thread::JoinHandle<()>)>,
}
impl Relay {
    pub fn bind(port: u16) -> Result<Self, String> {
        let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
        let listener =
            TcpListener::bind(addr).map_err(|e| format!("Cannot use local address {addr}: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let internal = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .and_then(|s| s.local_addr())
            .map_err(|e| e.to_string())?;
        Ok(Self {
            backend: SocketAddrV4::new(Ipv4Addr::LOCALHOST, internal.port()),
            counts: Counts::default(),
            listener: Some(listener),
            worker: None,
        })
    }

    // Only called after verification of the backend listener's PID.
    pub fn start(&mut self) -> Result<(), String> {
        let Some(socket) = self.listener.take() else {
            return Ok(());
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()
            .map_err(|e| e.to_string())?;
        let listener = {
            let _guard = runtime.enter();
            tokio::net::TcpListener::from_std(socket).map_err(|e| e.to_string())?
        };
        let (stop, done) = oneshot::channel();
        let backend = self.backend;
        let counts = self.counts.clone();
        let worker = thread::Builder::new()
            .name("socks-meter".into())
            .spawn(move || {
                runtime.spawn(async move {
                    let limit = Arc::new(tokio::sync::Semaphore::new(1024));
                    loop {
                        let Ok(permit) = limit.clone().acquire_owned().await else {
                            break;
                        };
                        let Ok((local, _)) = listener.accept().await else {
                            continue;
                        };
                        let counts = counts.clone();
                        tokio::spawn(async move {
                            let _permit = permit;
                            if let Ok(remote) = TcpStream::connect(backend).await {
                                let _ = local.set_nodelay(true);
                                let _ = remote.set_nodelay(true);
                                let _ = tokio::io::copy_bidirectional(
                                    &mut Stream(local, &counts.0[0]),
                                    &mut Stream(remote, &counts.0[1]),
                                )
                                .await;
                            }
                        });
                    }
                });
                let _ = runtime.block_on(done);
            })
            .map_err(|e| e.to_string())?;
        self.worker = Some((stop, worker));
        Ok(())
    }
}
impl Drop for Relay {
    fn drop(&mut self) {
        if let Some((stop, worker)) = self.worker.take() {
            let _ = stop.send(());
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        time::Duration,
    };
    #[test]
    fn loopback_counts_both_directions_and_releases_port() {
        let mut relay = Relay::bind(0).unwrap();
        let addr = relay.listener.as_ref().unwrap().local_addr().unwrap();
        let server = TcpListener::bind(relay.backend).unwrap();
        relay.start().unwrap();
        for n in 1..=2 {
            let mut client = std::net::TcpStream::connect(addr).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            client.write_all(&[5, 1, 0]).unwrap();
            let (mut peer, _) = server.accept().unwrap();
            peer.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut buf = [0; 3];
            peer.read_exact(&mut buf).unwrap();
            assert_eq!(buf, [5, 1, 0]);
            peer.write_all(&[5, 0]).unwrap();
            client.read_exact(&mut buf[..2]).unwrap();
            assert_eq!(&buf[..2], &[5, 0]);
            // Receiving data can precede the sender returning from poll_write.
            peer.shutdown(std::net::Shutdown::Write).unwrap();
            assert_eq!(client.read(&mut buf).unwrap(), 0);
            assert_eq!(relay.counts.bytes(), [2 * n, 3 * n]);
        }
        drop(relay);
        TcpListener::bind(addr).unwrap();
    }
}
