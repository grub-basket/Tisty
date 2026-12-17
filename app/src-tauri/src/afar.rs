use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

pub const REDIRECTS: usize = 5;

fn embedded(one: Ipv6Addr) -> Option<Ipv4Addr> {
    let [a, b, c, d, e, f, g, h] = one.segments();
    let tail = Ipv4Addr::from((u32::from(g) << 16) | u32::from(h));
    match [a, b, c, d, e, f] {
        [0, 0, 0, 0, 0, 0] | [0, 0, 0, 0, 0, 0xffff] | [0x64, 0xff9b, 0, 0, 0, 0] => Some(tail),
        [0x2002, ..] => Some(Ipv4Addr::from((u32::from(b) << 16) | u32::from(c))),
        _ => None,
    }
}

fn public_address(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(one) => {
            let [first, second, third, _] = one.octets();
            !(one.is_loopback()
                || one.is_private()
                || one.is_link_local()
                || one.is_unspecified()
                || one.is_multicast()
                || one.is_documentation()
                || first == 0
                || first >= 240
                || (first == 100 && (64..128).contains(&second))
                || (first == 198 && (18..20).contains(&second))
                || (first == 192 && second == 0 && third == 0))
        }
        IpAddr::V6(one) => match embedded(one) {
            Some(inner) => public_address(IpAddr::V4(inner)),
            None => {
                let head = one.segments()[0];
                !(one.is_loopback()
                    || one.is_unspecified()
                    || one.is_multicast()
                    || (head & 0xfe00) == 0xfc00
                    || (head & 0xffc0) == 0xfe80
                    || (head & 0xffc0) == 0xfec0
                    || one.segments()[..2] == [0x64, 0xff9b])
            }
        },
    }
}

// A stranger's file chooses the address, and a press here must not reach this machine or its network.
pub fn reaches_outside(address: &reqwest::Url) -> bool {
    let Some(port) = address.port_or_known_default() else {
        return false;
    };
    match address.host() {
        Some(url::Host::Ipv4(one)) => public_address(IpAddr::V4(one)),
        Some(url::Host::Ipv6(one)) => public_address(IpAddr::V6(one)),
        Some(url::Host::Domain(name)) => (name, port).to_socket_addrs().is_ok_and(|mut all| {
            let mut any = false;
            all.all(|one| {
                any = true;
                public_address(one.ip())
            }) && any
        }),
        None => false,
    }
}

type Lookup = dyn Fn(&str) -> std::io::Result<Vec<IpAddr>> + Send + Sync;

fn looked_up(name: &str) -> std::io::Result<Vec<IpAddr>> {
    Ok((name, 0).to_socket_addrs()?.map(|one| one.ip()).collect())
}

/// Checking a name and then letting the connection look it up again leaves a gap a name can
/// change its answer in. Here the one lookup is the one checked and the one connected to, on the
/// first request and on every redirect alike.
struct Pinned {
    lookup: Arc<Lookup>,
}

fn pinned(all: Vec<IpAddr>) -> Result<Vec<SocketAddr>, std::io::Error> {
    let refused = || std::io::Error::new(std::io::ErrorKind::PermissionDenied, "not outside");
    if all.is_empty() || !all.iter().all(|one| public_address(*one)) {
        return Err(refused());
    }
    Ok(all.into_iter().map(|one| SocketAddr::new(one, 0)).collect())
}

impl reqwest::dns::Resolve for Pinned {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let lookup = Arc::clone(&self.lookup);
        let name = name.as_str().to_string();
        Box::pin(async move {
            let all = tokio::task::spawn_blocking(move || lookup(&name)).await??;
            let addrs: reqwest::dns::Addrs = Box::new(pinned(all)?.into_iter());
            Ok::<_, Box<dyn std::error::Error + Send + Sync>>(addrs)
        })
    }
}

/// An IP written in the address never reaches the resolver, so `reaches_outside` stays the guard
/// for those, before asking and on each redirect. No proxy: one would look the name up itself,
/// past the check, and a proxy on this network is refused by the resolver anyway.
pub fn client(patience: Duration) -> reqwest::Result<reqwest::blocking::Client> {
    client_looking_up(patience, Arc::new(looked_up))
}

fn client_looking_up(
    patience: Duration,
    lookup: Arc<Lookup>,
) -> reqwest::Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .timeout(patience)
        .redirect(redirects())
        .no_proxy()
        .dns_resolver(Arc::new(Pinned { lookup }))
        .user_agent(concat!("tisty/", env!("CARGO_PKG_VERSION")))
        .build()
}

pub fn follows(hops: usize, to: &reqwest::Url) -> bool {
    hops < REDIRECTS && reaches_outside(to)
}

fn redirects() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if follows(attempt.previous().len(), attempt.url()) {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

#[cfg(test)]
#[path = "afar_test.rs"]
mod tests;
