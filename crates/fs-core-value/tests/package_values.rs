//! The values a package catalog shares: the package name, the exact version and the SHA-256 digest.
//!
//! Pattern: Conformance rows.

use fs_core_value::{
    CheckedName, DIGEST_LEN, Digest, PACKAGE_NAME_MAX, PackageName, PreReleaseId, VERSION_MAX,
    ValueProblem, Version,
};

#[test]
fn a_package_name_is_kept_as_written_and_refuses_what_is_unsafe_as_a_file_name() {
    for good in [
        "org.example.App",
        "a",
        "A_b-c.1",
        "x".repeat(PACKAGE_NAME_MAX).as_str(),
    ] {
        assert_eq!(PackageName::parse(good).unwrap().as_str(), good);
    }
    assert_eq!(PackageName::parse(""), Err(ValueProblem::Empty));
    assert_eq!(
        PackageName::parse(&"x".repeat(PACKAGE_NAME_MAX + 1)),
        Err(ValueProblem::TooLong)
    );
    for bad in [
        ".a", "-a", "a b", "a/b", " a", "a\n", "pérson", "a\0", "..", "a:b",
    ] {
        assert_eq!(
            PackageName::parse(bad),
            Err(ValueProblem::Character),
            "{bad:?}"
        );
    }
}

#[test]
fn a_version_reads_and_writes_the_same_text() {
    for text in [
        "0.0.0",
        "1.2.3",
        "1.2.3-rc.2",
        "1.0.0-alpha.1.x-y",
        "10.20.30-0",
    ] {
        assert_eq!(Version::parse(text).unwrap().to_string(), text);
    }
    assert_eq!(Version::parse("1.2.3").unwrap(), Version::new(1, 2, 3));
    assert_eq!(Version::new(1, 2, 3).core(), (1, 2, 3));
}

#[test]
fn a_version_refuses_what_semver_refuses() {
    assert_eq!(Version::parse(""), Err(ValueProblem::Empty));
    assert_eq!(Version::parse("1.2"), Err(ValueProblem::Empty));
    assert_eq!(Version::parse("1.2.3-"), Err(ValueProblem::Empty));
    assert_eq!(Version::parse("1.2.-3"), Err(ValueProblem::Empty));
    assert_eq!(Version::parse("1.2.3-a..b"), Err(ValueProblem::Empty));
    assert_eq!(
        Version::parse(&"1".repeat(VERSION_MAX + 1)),
        Err(ValueProblem::TooLong)
    );
    assert_eq!(Version::parse("1.2.3.4"), Err(ValueProblem::Character));
    for bad in [
        "01.2.3",
        "1.02.3",
        "1.2.3-01",
        "1.2.3+build",
        "v1.2.3",
        "1.2.x",
        "1.2.3~rc",
    ] {
        assert_eq!(Version::parse(bad), Err(ValueProblem::Character), "{bad}");
    }
    assert_eq!(
        Version::parse("99999999999999999999.0.0"),
        Err(ValueProblem::OutOfRange)
    );
}

#[test]
fn versions_are_ordered_by_the_precedence_of_the_standard() {
    let ordered = [
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
        "1.0.1",
        "1.1.0",
        "2.0.0",
    ];
    let versions: Vec<Version> = ordered.iter().map(|t| Version::parse(t).unwrap()).collect();
    assert!(versions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(versions[0].is_pre_release() && !versions[7].is_pre_release());
}

#[test]
fn a_digest_is_sixty_four_lower_case_hex_characters() {
    let text = "00ff".repeat(16);
    let digest = Digest::parse(&text).unwrap();
    assert_eq!(digest.to_string(), text);
    assert_eq!(digest.as_bytes()[..2], [0x00, 0xff]);
    assert_eq!(format!("{digest:?}"), format!("Digest({text})"));
    assert_eq!(
        Digest::from_bytes([7; DIGEST_LEN]),
        Digest::from_bytes([7; DIGEST_LEN])
    );
}

#[test]
fn a_digest_refuses_a_wrong_length_or_character_and_differs_in_any_byte() {
    assert_eq!(Digest::parse(""), Err(ValueProblem::Empty));
    assert_eq!(
        Digest::parse(&"a".repeat(63)),
        Err(ValueProblem::OutOfRange)
    );
    assert_eq!(Digest::parse(&"a".repeat(65)), Err(ValueProblem::TooLong));
    assert_eq!(Digest::parse(&"A".repeat(64)), Err(ValueProblem::Character));
    assert_eq!(Digest::parse(&"g".repeat(64)), Err(ValueProblem::Character));
    for index in [0, 15, 31] {
        let mut bytes = [9_u8; DIGEST_LEN];
        bytes[index] ^= 1;
        assert_ne!(
            Digest::from_bytes(bytes),
            Digest::from_bytes([9; DIGEST_LEN])
        );
    }
}

#[test]
fn a_package_name_that_ends_like_a_package_file_is_refused_in_any_case() {
    for ending in [
        ".rpm",
        ".deb",
        ".tar.gz",
        ".tgz",
        ".tar.zst",
        ".tar.xz",
        ".apk",
        ".msi",
        ".appimage",
        ".flatpak",
    ] {
        for text in [
            format!("x{ending}"),
            format!("pkg-1.0{}", ending.to_uppercase()),
        ] {
            assert_eq!(
                PackageName::parse(&text),
                Err(ValueProblem::NotInList),
                "{text}"
            );
        }
    }
    assert!(PackageName::parse("rpm").is_ok() && PackageName::parse("libdeb2.1").is_ok());
}

#[test]
fn a_package_name_is_never_trimmed_and_refuses_a_path_or_an_option() {
    for padded in [" a", "a ", "a\t", "\na"] {
        assert_eq!(
            PackageName::parse(padded),
            Err(ValueProblem::Character),
            "{padded:?}"
        );
    }
    for bad in ["../x", "/tmp/x", "dir/x", "--root=x", "-y", ".hidden"] {
        assert_eq!(
            PackageName::parse(bad),
            Err(ValueProblem::Character),
            "{bad}"
        );
    }
}

#[test]
fn the_pre_release_identifiers_are_read_without_the_text() {
    let version = Version::parse("1.2.3-rc.2.x-y").unwrap();
    assert_eq!(
        version.pre_release().collect::<Vec<_>>(),
        [
            PreReleaseId::Word("rc"),
            PreReleaseId::Number(2),
            PreReleaseId::Word("x-y")
        ]
    );
    assert_eq!(Version::new(1, 0, 0).pre_release().count(), 0);
}
