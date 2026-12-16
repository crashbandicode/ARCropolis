pub const RELEASES_URL: &str = "https://git.syntaxbyexample.com/api/v1/repos/intpa/ARCropolis/releases";
pub const UPDATE_ASSET: &str = "release.zip";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ForkRelease {
    pub upstream: (u64, u64, u64),
    pub patched: u64,
}

impl ForkRelease {
    pub fn parse(tag: &str) -> Option<ForkRelease> {
        let (version, revision) = tag.strip_prefix('v')?.split_once("-patched.")?;
        let patched = number(revision)?;
        let mut parts = version.split('.');
        let upstream = (number(parts.next()?)?, number(parts.next()?)?, number(parts.next()?)?);
        if parts.next().is_some() {
            return None;
        }
        Some(ForkRelease { upstream, patched })
    }

    pub fn of_build(package_version: &str, fork_release: &str) -> Option<ForkRelease> {
        // The first build called itself "patched"; published offers must still carry a number.
        let release = if fork_release == "patched" { "patched.1" } else { fork_release };
        ForkRelease::parse(&format!("v{}-{}", package_version, release))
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

pub fn newest_offer(package_version: &str, fork_release: &str, listed: &[Listed<'_>], betas: bool) -> Option<usize> {
    let current = ForkRelease::of_build(package_version, fork_release)?;
    listed.iter().enumerate()
        .filter(|(_, release)| !release.draft && (betas || !release.prerelease) && release.installable)
        .filter_map(|(index, release)| ForkRelease::parse(release.tag).map(|number| (index, number)))
        .filter(|(_, number)| *number > current)
        .max_by_key(|(_, number)| *number)
        .map(|(index, _)| index)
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
    fn patched_6_is_offered_patched_7() {
        assert_eq!(
            newest_offer("4.1.2", "patched.6", &[listed("v4.1.4-patched.7")], false),
            Some(0)
        );
        assert_eq!(newest_offer("4.1.2", "patched.6", &[listed("v4.1.4")], false), None);
        assert_eq!(newest_offer("4.1.4", "patched.7", &[listed("v4.1.4")], false), None);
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

    #[test]
    fn offer_requires_the_published_numbered_v_tag() {
        let choices = ["4.1.2-patched.7", "v4.1.3-patched", "v4.1.2-patched.7"];
        let selected = choices.map(|tag| newest_offer("4.1.2", "patched.6", &[listed(tag)], false));
        assert_eq!(selected, [None, None, Some(0)]);
    }

    #[test]
    fn fork_release_numbers_compare_as_numbers() {
        assert!(ForkRelease::parse("v4.1.1-patched.10") > ForkRelease::parse("v4.1.1-patched.9"));
        assert!(ForkRelease::parse("v4.1.2-patched.6") > ForkRelease::parse("v4.1.1-patched.7"));
        assert_eq!(ForkRelease::of_build("4.1.1", "patched"), ForkRelease::parse("v4.1.1-patched.1"));
        for invalid in ["v4.1.1", "v4.1-patched.1", "v4.1.1-patched.x", "v4.1.1-patched.1-extra", "v4.1.1-patched."] {
            assert_eq!(ForkRelease::parse(invalid), None);
        }
        assert_eq!(newest_offer("invalid", "patched.5", &[listed("v4.1.2-patched.6")], true), None);
    }

    #[test]
    fn drafts_and_unasked_betas_are_not_offered() {
        let releases = [
            Listed { draft: true, ..listed("v4.1.9-patched.1") },
            Listed { prerelease: true, ..listed("v4.1.3-patched.1") },
            listed("v4.1.2-patched.1"),
        ];
        assert_eq!(newest_offer("4.1.1", "patched.5", &releases, false), Some(2));
        assert_eq!(newest_offer("4.1.1", "patched.5", &releases, true), Some(1));
    }

    #[test]
    fn a_release_without_the_update_zip_is_not_offered() {
        let releases = [
            Listed { installable: false, ..listed("v4.1.3-patched.1") },
            listed("v4.1.2-patched.1"),
        ];
        assert_eq!(newest_offer("4.1.1", "patched.5", &releases, true), Some(1));
    }

    #[test]
    fn the_release_list_is_the_forks_own() {
        assert_eq!(RELEASES_URL, "https://git.syntaxbyexample.com/api/v1/repos/intpa/ARCropolis/releases");
        assert!(!RELEASES_URL.contains("github"));
        assert!(!RELEASES_URL.contains("Raytwo"));
    }
}
