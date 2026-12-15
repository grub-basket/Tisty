use crate::model::{RecordId, Task, TaskId};

const PULLS: [&str; 4] = ["pull", "pulls", "merge_requests", "pull-requests"];
const ISSUES: &str = "issues";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub repo: Option<String>,
    pub number: Option<u64>,
    pulled: bool,
}

// Never a local path: it names a folder and its owner on one computer, and the log reaches all of them.
pub fn read(url: &str) -> Option<Link> {
    let (scheme, rest) = url.trim().split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = without_port(host).to_ascii_lowercase();
    if host.is_empty()
        || !host
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || b".-_".contains(&one))
    {
        return None;
    }
    let parts: Vec<String> = path
        .split('/')
        .filter(|one| !one.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let at = parts
        .iter()
        .position(|one| PULLS.contains(&one.as_str()) || one == ISSUES);
    let Some(at) = at else {
        return Some(Link {
            repo: None,
            number: None,
            pulled: false,
        });
    };
    let owned: Vec<&str> = parts[..at]
        .iter()
        .map(String::as_str)
        .filter(|one| *one != "-")
        .collect();
    let plain = owned.iter().all(|one| {
        !one.contains("..") && !one.contains('\\') && !one.contains(char::is_whitespace)
    });
    Some(Link {
        repo: (owned.len() >= 2 && plain).then(|| format!("{host}/{}", owned.join("/"))),
        number: parts.get(at + 1).and_then(|one| one.parse().ok()),
        pulled: parts[at] != ISSUES,
    })
}

/// The number of the pull or merge request a link names, never an issue's.
pub fn pull_number(url: &str) -> Option<u64> {
    read(url)
        .filter(|link| link.pulled)
        .and_then(|link| link.number)
}

/// The pull requests a text names: a link to one, or «PR #N» (also «PR#N»). A bare «#N» could be
/// an issue or a tag, so it names none.
pub fn pulls_named(text: &str) -> Vec<u64> {
    let mut named = Vec::new();
    for word in text.split_whitespace() {
        let Some(at) = word.find("http") else {
            continue;
        };
        let link = word[at..].trim_end_matches(|one: char| ")]>\"'.,;:".contains(one));
        if let Some(number) = pull_number(link) {
            named.push(number);
        }
    }
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut from = 0;
    while let Some(found) = lower[from..].find("pr") {
        let at = from + found;
        from = at + 2;
        if at > 0 && bytes[at - 1].is_ascii_alphanumeric() {
            continue;
        }
        let rest = lower[at + 2..].trim_start_matches(char::is_whitespace);
        let Some(digits) = rest.strip_prefix('#') else {
            continue;
        };
        let number: String = digits.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(number) = number.parse() {
            named.push(number);
        }
    }
    named.sort_unstable();
    named.dedup();
    named
}

pub fn is_web(url: &str) -> bool {
    read(url).is_some()
}

/// Past this a link is no link a person would read, and the log carries it to every computer.
pub const LINK_AT_MOST: usize = 2_000;

/// What is kept of a record's link reaches every computer as it was written, so it holds no name
/// or key before its host, no space and nothing that is not printed.
pub fn keepable(url: &str) -> bool {
    let url = url.trim();
    is_web(url)
        && !names_someone(url)
        && url.chars().count() <= LINK_AT_MOST
        && !url
            .chars()
            .any(|one| one.is_control() || one.is_whitespace())
}

/// A user, a password or a token before the host, or a parameter that holds a secret.
pub fn names_someone(url: &str) -> bool {
    let url = url.trim();
    let before_host = url.split_once("://").is_some_and(|(_, rest)| {
        let rest = rest.split(['?', '#']).next().unwrap_or_default();
        rest.split('/').next().unwrap_or_default().contains('@')
    });
    let (_, query, fragment) = cut(url);
    before_host
        || [query, fragment]
            .into_iter()
            .flatten()
            .any(|part| part.split('&').any(secret_named))
}

/// The link without what stands before its host, cut at the host's own `@`, nor its secrets.
pub fn without_someone(url: &str) -> String {
    if !names_someone(url) {
        return url.to_string();
    }
    let url = url.trim();
    let (head, rest) = match url.split_once("://") {
        Some((scheme, rest)) => (format!("{scheme}://"), rest),
        None => (String::new(), url),
    };
    let ends = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, after) = rest.split_at(ends);
    let host = match head.is_empty() {
        true => authority,
        false => authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host),
    };
    let (path, query, fragment) = cut(after);
    let mut out = format!("{head}{host}{path}");
    for (mark, part) in [('?', query), ('#', fragment)] {
        if let Some(kept) = part.map(kept_params).filter(|one| !one.is_empty()) {
            out.push(mark);
            out.push_str(&kept);
        }
    }
    out
}

/// The link with every parameter `drop` names taken out of its query and fragment; the rest stays
/// as written, and a link that loses nothing comes back untouched.
pub fn without_params(url: &str, drop: impl Fn(&str) -> bool) -> String {
    let (path, query, fragment) = cut(url);
    if ![query, fragment]
        .into_iter()
        .flatten()
        .any(|part| routed(part).1.split('&').any(&drop))
    {
        return url.to_string();
    }
    let mut out = path.to_string();
    for (mark, part) in [('?', query), ('#', fragment)] {
        let Some(part) = part else {
            continue;
        };
        let (route, params) = routed(part);
        let kept: Vec<&str> = params.split('&').filter(|one| !drop(one)).collect();
        if !route.is_empty() || !kept.is_empty() {
            out.push(mark);
            out.push_str(route);
            out.push_str(&kept.join("&"));
        }
    }
    out
}

/// The parameters of a link's query and fragment whose name says they hold a secret, as written.
pub fn secret_params(url: &str) -> Vec<&str> {
    let (_, query, fragment) = cut(url);
    [query, fragment]
        .into_iter()
        .flatten()
        .flat_map(|part| routed(part).1.split('&'))
        .filter(|one| secret_named(one))
        .collect()
}

// A fragment such as `#/settings?tab=1` is a route of its own before its parameters.
fn routed(part: &str) -> (&str, &str) {
    match part.find('?') {
        Some(at) => part.split_at(at + 1),
        None => ("", part),
    }
}

/// The link without a name or password before its host.
pub fn without_user(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_string();
    };
    let ends = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, after) = rest.split_at(ends);
    match authority.rsplit_once('@') {
        Some((_, host)) => format!("{scheme}://{host}{after}"),
        None => url.to_string(),
    }
}

fn cut(url: &str) -> (&str, Option<&str>, Option<&str>) {
    let (before, fragment) = match url.split_once('#') {
        Some((before, fragment)) => (before, Some(fragment)),
        None => (url, None),
    };
    let (path, query) = match before.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (before, None),
    };
    (path, query, fragment)
}

fn kept_params(part: &str) -> String {
    part.split('&')
        .filter(|one| !secret_named(one))
        .collect::<Vec<_>>()
        .join("&")
}

const SECRET_WORDS: [&str; 17] = [
    "token",
    "code",
    "key",
    "secret",
    "sig",
    "signature",
    "password",
    "passwd",
    "pwd",
    "auth",
    "authorization",
    "credential",
    "credentials",
    "session",
    "jwt",
    "bearer",
    "otp",
];

// Run together, as `accesstoken`: `key` is left out, or `monkey` would be a secret.
const SECRET_ENDS: [&str; 4] = ["token", "secret", "password", "apikey"];

pub fn secret_named(param: &str) -> bool {
    let Some((name, _)) = param.split_once('=') else {
        return false;
    };
    decoded(name)
        .to_ascii_lowercase()
        .split(|one: char| !one.is_ascii_alphanumeric())
        .any(|word| {
            SECRET_WORDS.contains(&word) || SECRET_ENDS.iter().any(|end| word.ends_with(end))
        })
}

// Words that name a secret only now and then: `?code=200`, `?key=name` and `?session=fall` hold none.
const WEAK_WORDS: [&str; 5] = ["code", "key", "session", "auth", "authorization"];

/// A secret-named parameter whose name says so only with one of the weak words.
pub fn weakly_secret(param: &str) -> bool {
    let Some((name, _)) = param.split_once('=') else {
        return false;
    };
    let name = decoded(name).to_ascii_lowercase();
    let secret: Vec<&str> = name
        .split(|one: char| !one.is_ascii_alphanumeric())
        .filter(|word| {
            SECRET_WORDS.contains(word) || SECRET_ENDS.iter().any(|end| word.ends_with(end))
        })
        .collect();
    !secret.is_empty() && secret.iter().all(|word| WEAK_WORDS.contains(word))
}

fn decoded(name: &str) -> String {
    let bytes = name.as_bytes();
    let hex = |one: u8| (one as char).to_digit(16);
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = (bytes[at] == b'%' && at + 2 < bytes.len())
            .then(|| Some(hex(bytes[at + 1])? * 16 + hex(bytes[at + 2])?))
            .flatten();
        match escaped {
            Some(one) => {
                out.push(one as u8);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn repo_of(url: &str) -> Option<String> {
    read(url)?.repo
}

// Two sessions that note the same pull request on a task meet in one record.
pub fn record_id(task: TaskId, url: &str) -> RecordId {
    let said = match read(url) {
        Some(Link {
            repo: Some(repo),
            number: Some(number),
            pulled,
        }) => format!(
            "{} {task} {repo} {number}",
            if pulled { "pull" } else { ISSUES }
        ),
        _ => format!("link {task} {}", url.trim().trim_end_matches('/')),
    };
    printed_id(&said)
}

// A branch noted before its pull request opened meets the same branch noted by another session.
pub fn branch_record_id(task: TaskId, repo: &str, branch: &str) -> RecordId {
    printed_id(&format!("branch {task} {repo} {branch}"))
}

fn printed_id(said: &str) -> RecordId {
    let printed = crate::attach::printed(said.as_bytes());
    ulid::Ulid::from(u128::from_str_radix(&printed[..32], 16).unwrap_or_default())
}

pub fn repo_named(said: &str) -> Option<String> {
    let said = said.trim().to_ascii_lowercase();
    let bare = ["https://", "http://"]
        .iter()
        .find_map(|scheme| said.strip_prefix(scheme))
        .unwrap_or(&said);
    let bare = bare.trim_end_matches('/').trim_end_matches(".git");
    let parts: Vec<&str> = bare.split('/').collect();
    let host = parts.first().copied().unwrap_or_default();
    let host_fits = host.contains('.')
        && host
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || b".-_".contains(&one));
    let path_fits = parts[1..].iter().all(|one| {
        !one.bytes().all(|byte| byte == b'.')
            && one
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
    });
    (parts.len() >= 3 && host_fits && path_fits).then(|| parts.join("/"))
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LinkedPr {
    pub url: String,
    pub repo: String,
    pub number: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

// Notes written before records existed only link their pull requests; they read apart, with no stage.
pub fn linked_prs(task: &Task) -> Vec<LinkedPr> {
    linked_prs_among(task, &[])
}

fn linked_prs_among(task: &Task, pages: &[String]) -> Vec<LinkedPr> {
    let recorded: Vec<RecordId> = task
        .records
        .iter()
        .flat_map(|one| {
            [
                Some(one.id),
                one.url.as_deref().map(|url| record_id(task.id, url)),
            ]
        })
        .flatten()
        .collect();
    let mut seen: Vec<RecordId> = Vec::new();
    let mut all: Vec<LinkedPr> = task
        .references_with(pages)
        .into_iter()
        .filter_map(|one| {
            let url = without_someone(&one.target);
            if !keepable(&url) {
                return None;
            }
            let Link {
                repo: Some(repo),
                number: Some(number),
                pulled: true,
            } = read(&url)?
            else {
                return None;
            };
            let id = record_id(task.id, &url);
            if recorded.contains(&id) || seen.contains(&id) {
                return None;
            }
            seen.push(id);
            Some(LinkedPr {
                url,
                repo,
                number,
                label: one.label.filter(|said| !said.trim().is_empty()),
            })
        })
        .collect();
    all.sort_by(|a, b| (&a.repo, a.number).cmp(&(&b.repo, b.number)));
    all
}

// A part's own record of the same pull request already tells it, under the part.
pub fn linked_prs_beside_parts(state: &crate::state::State, task: &Task) -> Vec<LinkedPr> {
    beside_parts(state, task, linked_prs(task))
}

/// As `linked_prs_beside_parts`, with what the task's page and its steps' pages link to, its «Notes» among them.
pub fn linked_prs_in_pages(
    state: &crate::state::State,
    docs: &std::path::Path,
    task: &Task,
) -> Vec<LinkedPr> {
    let pages: Vec<String> = crate::task_docs::of(state, task.id)
        .into_iter()
        .chain(crate::task_docs::step_pages_of(state, task.id))
        .filter_map(|kept| crate::docs::read(docs, &kept.file).ok())
        .collect();
    beside_parts(state, task, linked_prs_among(task, &pages))
}

fn beside_parts(state: &crate::state::State, task: &Task, linked: Vec<LinkedPr>) -> Vec<LinkedPr> {
    let held: Vec<(String, u64)> = state
        .parts_of(task.id)
        .flat_map(|part| part.records.iter())
        .filter_map(|one| read(one.url.as_deref()?))
        .filter_map(|link| Some((link.repo?, link.number?)))
        .collect();
    linked
        .into_iter()
        .filter(|one| !held.contains(&(one.repo.clone(), one.number)))
        .collect()
}

pub fn is_full_commit(said: &str) -> bool {
    matches!(said.len(), 40 | 64) && said.bytes().all(|one| one.is_ascii_hexdigit())
}

fn without_port(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.bytes().all(|one| one.is_ascii_digit()) => {
            name
        }
        _ => host,
    }
}

#[cfg(test)]
#[path = "record_link_test.rs"]
mod tests;
