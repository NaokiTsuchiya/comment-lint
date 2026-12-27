use std::sync::LazyLock;

use regex::Regex;

use crate::directive::Directives;

static PINNED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(-\s+)?uses:\s*[^\s@]+@[0-9a-f]{40}\s*$").expect("the pattern is valid")
});

static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([\w./-]*[/-])?v?\d+(\.\d+)*(-[0-9A-Za-z][0-9A-Za-z.-]*)?$")
        .expect("the pattern is valid")
});

static PERMISSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^\s*((actions|artifact-metadata|attestations|checks|code-quality|contents",
        r"|copilot-requests|deployments|discussions|id-token|issues|packages|pages",
        r"|pull-requests|security-events|statuses|vulnerability-alerts)",
        r":\s*(read|write|none)|permissions:\s*(read-all|write-all|\{\s*\}))\s*$",
    ))
    .expect("the pattern is valid")
});

pub fn is_version_of_pin(code: &str, text: &str, directives: &Directives) -> bool {
    let (version, is_rest_directive) = match text.split_once(" #") {
        Some((version, rest)) => (version.trim_end(), directives.is_match(rest.trim_start())),
        None => (text, true),
    };
    is_rest_directive && PINNED.is_match(code) && VERSION.is_match(version)
}

pub fn is_permission(code: &str) -> bool {
    PERMISSION.is_match(code)
}

#[cfg(test)]
mod tests {
    use super::{is_permission, is_version_of_pin};
    use crate::directive::Directives;

    const PIN: &str = "- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 ";

    fn is_version(code: &str, text: &str) -> bool {
        is_version_of_pin(code, text, &Directives::new(&[]).unwrap())
    }

    #[test]
    fn reads_the_versions_that_tools_write() {
        for text in [
            "v7.0.1",
            "7",
            "v7.0.0-beta.2",
            "codeql-bundle-v2.1",
            "sub/action/v1.2",
            "v4.1.0 # zizmor: ignore[unpinned-uses]",
            "v4.1.0  # arbitre ignore=unpinned-uses",
        ] {
            assert!(is_version(PIN, text), "{text}");
        }
        for text in [
            "",
            "latest",
            "latest v7",
            "v7 is broken",
            "v7.0.1 # do not update",
            "do not update # zizmor: ignore[unpinned-uses]",
        ] {
            assert!(!is_version(PIN, text), "{text}");
        }
    }

    #[test]
    fn a_version_needs_a_full_commit_sha() {
        let sha = "3d3c42e5aac5ba805825da76410c181273ba90b1";
        assert!(is_version(
            &format!("    uses: a/b/.github/workflows/c.yml@{sha} "),
            "v1"
        ));
        for code in [
            "- uses: actions/checkout@v7 ".to_string(),
            format!("- uses: actions/checkout@{} ", &sha[1..]),
            format!("- uses: actions/checkout@{sha}0 "),
            format!("- run: actions/checkout@{sha} "),
        ] {
            assert!(!is_version(&code, "v1"), "{code}");
        }
    }

    #[test]
    fn reads_the_permissions_of_a_token() {
        for code in [
            "  contents: read ",
            "id-token: write",
            "  vulnerability-alerts: none ",
            "permissions: read-all ",
            "permissions: {} ",
        ] {
            assert!(is_permission(code), "{code}");
        }
        for code in [
            "contents: readonly ",
            "foo-contents: read ",
            "other: read ",
            "permissions: ",
            "contents: read-all ",
        ] {
            assert!(!is_permission(code), "{code}");
        }
    }
}
