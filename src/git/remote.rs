//! Git remote operations: origin-URL parsing.

use std::path::Path;

use super::open_repo_at;

/// Split a git remote URL into its host and the path segment after it,
/// rejecting any URL that is not a canonical hosted remote: a known scheme
/// (`http`/`https`/`ssh`) or SSH shorthand (`user@host:path`). Local schemes
/// (`file://`), bare/absolute filesystem paths, and relative paths all
/// return `None` so they can never be mistaken for a hosted `owner/repo`.
fn split_host_and_path(url: &str) -> Option<(&str, &str)> {
    if !url.contains("://") {
        // SSH shorthand: git@host:owner/repo.git
        let colon_pos = url.find(':')?;
        let userinfo = &url[..colon_pos];
        if !userinfo.contains('@') {
            return None;
        }
        let path = &url[colon_pos + 1..];
        // An absolute path (`git@host:/foo/bar.git`) is a filesystem path,
        // not a hosted owner/repo slug; reject it.
        if path.starts_with('/') {
            return None;
        }
        let host = userinfo.rsplit_once('@').map_or(userinfo, |(_, h)| h);
        if host.is_empty() {
            return None;
        }
        return Some((host, path));
    }

    let (scheme, without_scheme) = url.split_once("://")?;
    if !matches!(scheme, "http" | "https" | "ssh") {
        return None;
    }
    let slash_pos = without_scheme.find('/')?;
    let host_part = &without_scheme[..slash_pos];
    let host = host_part.rsplit_once('@').map_or(host_part, |(_, h)| h);
    if host.is_empty() {
        return None;
    }
    Some((host, &without_scheme[slash_pos + 1..]))
}

/// The owner segment of a hosted remote URL, via
/// [`parse_slug_from_remote_url`] so a local path's first component can never
/// pass as one.
pub(crate) fn parse_owner_from_remote_url(url: &str) -> Option<String> {
    parse_slug_from_remote_url(url)
        .and_then(|s| s.split_once('/').map(|(owner, _)| owner.to_string()))
}

/// The owner from a repo's `origin` remote, or `None` when there is no repo,
/// no origin, or no parse.
pub fn get_remote_owner(path: &Path) -> Option<String> {
    let repo = open_repo_at(path).ok()?;
    let remote = repo.find_remote("origin").ok()?;
    let url = remote.url().ok()?;
    parse_owner_from_remote_url(url)
}

/// The bare owner for display plus an `owner@host` key for grouping, from one
/// parse, so two same-named owners on different hosts never share a bucket.
/// `None` under the same conditions as [`parse_owner_from_remote_url`].
pub(crate) fn parse_owner_with_key_from_remote_url(url: &str) -> Option<(String, String)> {
    let owner = parse_owner_from_remote_url(url)?;
    let (host, _) = split_host_and_path(url)?;
    // Hostnames are case-insensitive, so two spellings of one host must not
    // produce two buckets.
    let key = format!("{owner}@{}", host.to_ascii_lowercase());
    Some((owner, key))
}

/// `parse_owner_with_key_from_remote_url` against a repo's `origin`, in one
/// lookup. `None` under the same conditions as [`get_remote_owner`].
pub fn get_remote_owner_with_key(path: &Path) -> Option<(String, String)> {
    let repo = open_repo_at(path).ok()?;
    let remote = repo.find_remote("origin").ok()?;
    let url = remote.url().ok()?;
    parse_owner_with_key_from_remote_url(url)
}

/// The `owner/repo` slug of a remote URL, without any `.git` suffix or
/// trailing slash. `None` unless the URL is a canonical hosted repo: an
/// `http`, `https` or `ssh` scheme, or SSH shorthand, with exactly an
/// `owner/repo` path.
pub(crate) fn parse_slug_from_remote_url(url: &str) -> Option<String> {
    let (_, path) = split_host_and_path(url)?;
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let mut segments = path.split('/').filter(|s| !s.is_empty());
    let owner = segments.next()?;
    let repo = segments.next()?;
    // A hosted repo is exactly `owner/repo`; anything deeper is not one.
    if segments.next().is_some() {
        return None;
    }
    Some(format!("{}/{}", owner, repo))
}

/// The slug from a repo's `origin` remote, or `None` when there is no repo,
/// no origin, or no parse.
pub fn get_remote_slug(path: &Path) -> Option<String> {
    let repo = open_repo_at(path).ok()?;
    let remote = repo.find_remote("origin").ok()?;
    let url = remote.url().ok()?;
    parse_slug_from_remote_url(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key scopes the owner by host, lowercased, so one login on two
    /// hosts never shares a bucket and two spellings of one host always do.
    /// A non-hosted remote resolves to no identity at all.
    #[test]
    fn parse_owner_with_key_scopes_identity_by_lowercased_host() {
        let cases = [
            ("git@github.com:acme/x.git", Some("acme@github.com")),
            ("https://gitlab.com/acme/y.git", Some("acme@gitlab.com")),
            ("git@GitHub.COM:acme/x.git", Some("acme@github.com")),
            ("https://GitHub.com/acme/x.git", Some("acme@github.com")),
            ("file:///srv/git/foo.git", None),
        ];
        for (url, key) in cases {
            assert_eq!(
                parse_owner_with_key_from_remote_url(url),
                key.map(|key| ("acme".to_string(), key.to_string())),
                "{url}"
            );
        }
    }
}
