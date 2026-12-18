use tisty_core::api::mcp::agent::{a_link_with_a_password, a_secret_of_a_source};
use tisty_core::api::tasks::record_link::{secret_params, without_params, without_user};
use tisty_core::{State, Task, TaskId};

const TRACKING: [&str; 4] = ["notification_referrer_id", "ref_src", "fbclid", "gclid"];

/// The source as it is kept: GitHub's other spellings as its page, without tracking or secrets.
pub(super) fn kept(source: &str) -> (String, Vec<String>) {
    let one = source.trim();
    let one = github_page(one).unwrap_or_else(|| one.to_string());
    let mut dropped: Vec<String> = secret_params(&one)
        .into_iter()
        .filter(|param| a_secret_of_a_source(param))
        .map(|param| {
            let name = param.split('=').next().unwrap_or_default();
            format!("the `{name}` parameter of `source`")
        })
        .collect();
    if a_link_with_a_password(&one) {
        dropped.push("the password before the host of `source`".into());
    }
    let one = without_params(&without_user(&one), |param| {
        tracking(param) || a_secret_of_a_source(param)
    });
    (one, dropped)
}

fn tracking(param: &str) -> bool {
    let name = param
        .split('=')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    name.starts_with("utm_") || TRACKING.contains(&name.as_str())
}

const CLONED: [&str; 2] = ["git@github.com:", "ssh://git@github.com/"];
const API: [&str; 2] = [
    "https://api.github.com/repos/",
    "http://api.github.com/repos/",
];
const BARE: [&str; 5] = [
    "http://github.com/",
    "https://www.github.com/",
    "http://www.github.com/",
    "github.com/",
    "www.github.com/",
];

fn github_page(said: &str) -> Option<String> {
    let lower = said.to_ascii_lowercase();
    let after = |all: &[&str]| {
        all.iter()
            .find(|one| lower.starts_with(**one))
            .map(|one| &said[one.len()..])
    };
    if let Some(rest) = after(&CLONED) {
        return Some(format!("https://github.com/{}", without_git(rest)));
    }
    if let Some(rest) = after(&API) {
        return api_page(rest).map(|page| format!("https://github.com/{page}"));
    }
    if let Some(rest) = after(&BARE) {
        return Some(format!("https://github.com/{rest}"));
    }
    short_page(said)
}

fn without_git(path: &str) -> String {
    let (path, rest) = path.split_at(path.find(['?', '#']).unwrap_or(path.len()));
    let path = path.trim_end_matches('/');
    format!("{}{rest}", path.strip_suffix(".git").unwrap_or(path))
}

fn api_page(path: &str) -> Option<String> {
    let (path, query) = path.split_at(path.find(['?', '#']).unwrap_or(path.len()));
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    let [owner, repo, kind, number] = parts.as_slice() else {
        return None;
    };
    let kind = match kind.to_ascii_lowercase().as_str() {
        "pulls" => "pull",
        "issues" => "issues",
        _ => return None,
    };
    number
        .bytes()
        .all(|one| one.is_ascii_digit())
        .then(|| format!("{owner}/{repo}/{kind}/{number}{query}"))
}

fn short_page(said: &str) -> Option<String> {
    let (repo, number) = said.split_once('#')?;
    let (owner, name) = repo.split_once('/')?;
    let plain = |one: &str| {
        !one.is_empty()
            && !one.starts_with('.')
            && one
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    };
    let numbered = !number.is_empty() && number.bytes().all(|one| one.is_ascii_digit());
    (plain(owner) && plain(name) && numbered)
        .then(|| format!("https://github.com/{owner}/{name}/issues/{number}"))
}

/// «sereno#1», «sereno: #1» and «Sereno #1» name the same message, and a second filing of one
/// is a duplicate however it was written.
pub(super) fn alike(source: &str) -> String {
    let one = kept(source).0.to_lowercase();
    if let Some(page) = web_page(&one) {
        return page;
    }
    let mut out = String::with_capacity(one.len());
    let mut space = false;
    for c in one.chars() {
        match c.is_whitespace() {
            true => space = !out.is_empty(),
            false => {
                if c == '#' {
                    while out.ends_with(':') || out.ends_with(' ') {
                        out.pop();
                    }
                } else if space {
                    out.push(' ');
                }
                space = false;
                out.push(c);
            }
        }
    }
    out
}

/// A link names one page whatever its anchor or closing slash; its query or a route after `#`
/// can name another page.
fn web_page(link: &str) -> Option<String> {
    let rest = link
        .strip_prefix("https://")
        .or_else(|| link.strip_prefix("http://"))?;
    let scheme = &link[..link.len() - rest.len()];
    if let Some((_, route)) = rest.split_once('#')
        && (route.contains('/') || route.starts_with('!'))
    {
        return Some(link.to_string());
    }
    let rest = rest.split('#').next().unwrap_or_default();
    let (path, query) = match rest.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (rest, None),
    };
    let mut page = format!("{scheme}{}", path.trim_end_matches('/'));
    if let Some(query) = query.filter(|one| !one.is_empty()) {
        page.push('?');
        page.push_str(query);
    }
    Some(page)
}

// Spellings of one source filed apart before they were read alike: the live one answers for all.
pub(super) fn already(state: &State, source: &str) -> Option<TaskId> {
    let want = one_number(&alike(source));
    state
        .sourced
        .iter()
        .filter(|(one, _)| one_number(&alike(one)) == want)
        .map(|(_, id)| *id)
        .max_by_key(|id| {
            let open = state.tasks.get(id).is_some_and(Task::is_open);
            (open, !state.is_erased(*id), *id)
        })
}

// On GitHub a pull request and an issue share their numbers, and `owner/repo#n` names either.
fn one_number(page: &str) -> String {
    let Some(path) = page.strip_prefix("https://github.com/") else {
        return page.to_string();
    };
    match path.split('/').collect::<Vec<_>>().as_slice() {
        [owner, repo, "pull", number] if number.bytes().all(|one| one.is_ascii_digit()) => {
            format!("https://github.com/{owner}/{repo}/issues/{number}")
        }
        _ => page.to_string(),
    }
}

#[cfg(test)]
#[path = "sourced_test.rs"]
mod tests;
