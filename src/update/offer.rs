pub const RELEASES_URL: &str = "https://git.syntaxbyexample.com/api/v1/repos/intpa/ARCropolis/releases";
pub const UPDATE_ASSET: &str = "release.zip";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ForkRelease {
    pub upstream: (u64, u64, u64),
    pub patched: u64,
}

impl ForkRelease {
    pub fn parse(tag: &str) -> Option<ForkRelease> {
        let tag = tag.strip_prefix('v').unwrap_or(tag);
        let (version, patched) = tag.split_once("-patched")?;
        let patched = if patched.is_empty() {
            1
        } else {
            number(patched.strip_prefix('.')?)?
        };
        let mut parts = version.split('.');
        let upstream = (number(parts.next()?)?, number(parts.next()?)?, number(parts.next()?)?);
        if parts.next().is_some() {
            return None;
        }
        Some(ForkRelease { upstream, patched })
    }

    pub fn of_build(package_version: &str, fork_release: &str) -> Option<ForkRelease> {
        ForkRelease::parse(&format!("{}-{}", package_version, fork_release))
    }
}

fn number(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

pub struct Listed<'a> {
    pub tag: &'a str,
    pub draft: bool,
    pub prerelease: bool,
    pub installable: bool,
}

pub fn newest_offer(package_version: &str, _fork_release: &str, listed: &[Listed<'_>], betas: bool) -> Option<usize> {
    let current = semver::Version::parse(package_version).expect("Failed to parse version strings!");
    let (index, target) = listed.iter().enumerate().filter(|(_, release)| !release.draft && (betas || !release.prerelease))
        .map(|(index, release)| {
            let target = semver::Version::parse(release.tag.trim_start_matches('v'))
                .expect("Failed to parse version strings!");
            (index, target)
        })
        .max_by(|left, right| left.1.cmp(&right.1))?;
    if (current.pre.is_empty() && !target.pre.is_empty()) || target > current {
        Some(index)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(tag: &str) -> Listed<'_> {
        Listed { tag, draft: false, prerelease: false, installable: true }
    }

    #[test]
    fn upstreams_build_is_never_offered() {
        assert_eq!(newest_offer("4.1.1", "patched.5", &[listed("v4.1.2")], true), None);
    }

    #[test]
    fn this_builds_own_release_is_not_offered() {
        assert_eq!(newest_offer("4.1.1", "patched.5", &[listed("v4.1.1-patched.5")], true), None);
    }

    #[test]
    fn a_newer_fork_release_is_offered() {
        let releases = [listed("v4.1.1-patched.5"), listed("v4.1.2-patched.6")];
        assert_eq!(newest_offer("4.1.1", "patched.5", &releases, true), Some(1));
    }
}
