const REQUIRED: &[&str] = &[
    "gcc-libs",
    "glibc",
    "libglvnd",
    "libx11",
    "libxcb",
    "libxcursor",
    "libxi",
    "libxkbcommon",
    "libxkbcommon-x11",
    "libxrandr",
    "mesa",
    "vulkan-icd-loader",
    "wayland",
];

fn declared_depends() -> Vec<String> {
    let pkgbuild = include_str!("../packaging/aur/PKGBUILD.in");
    let line = pkgbuild
        .lines()
        .find(|l| l.starts_with("depends="))
        .expect("depends line");
    line.trim_start_matches("depends=(")
        .trim_end_matches(')')
        .split_whitespace()
        .map(|p| p.trim_matches('\'').to_string())
        .collect()
}

#[test]
fn aur_depends_lists_every_library_the_binary_loads_at_run_time() {
    let declared = declared_depends();
    let missing: Vec<&str> = REQUIRED
        .iter()
        .copied()
        .filter(|p| !declared.iter().any(|d| d == p))
        .collect();
    assert!(missing.is_empty(), "depends lacks {missing:?}");
}
