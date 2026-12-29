//! The release package: the release executables, `vkrgss` and the guest executables of games
//! of RGSS1 and RGSS2 and of games of RGSS3 that it starts from beside itself, with the
//! documents and licence texts that accompany them, in one archive under `target/dist/`, and
//! the archive's SHA-256 checksum beside it. The archive is written by `tar` and the checksum
//! by `sha256sum`. The package is for the target of the machine the command runs on, Linux on
//! x86_64 or on aarch64; it is not cross-compiled.
//!
//! The three executables are built in one build with libcrypt linked statically
//! (`VKRGSS_STATIC_CRYPT=1`, read by the build scripts of `vkrgss-ruby-sys` and
//! `vkrgss-ruby192-sys`), because the shared library has a different name on Ubuntu and on
//! Fedora. The command looks for the static library before the build and reads the needed
//! libraries of each executable with `readelf` after it.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};

/// The architectures, as [`std::env::consts::ARCH`] names them, that have a package for Linux.
const ARCHES: [&str; 2] = ["x86_64", "aarch64"];

/// The arguments of the build, after the cargo executable.
pub(crate) const BUILD: [&str; 9] = [
    "build",
    "--release",
    "--locked",
    "-p",
    "vkrgss",
    "-p",
    "vkrgss-guest-rgss12",
    "-p",
    "vkrgss-guest-rgss3",
];

/// The variable that makes the build scripts of the interpreter crates link libcrypt
/// statically.
const STATIC_CRYPT: (&str, &str) = ("VKRGSS_STATIC_CRYPT", "1");

/// The static library the build needs.
const CRYPT_ARCHIVE: &str = "libcrypt.a";

/// Where the build leaves the executable, below the workspace root.
const EXECUTABLE: &str = "target/release/vkrgss";

/// Where the build leaves the guest executable of games of RGSS1 and RGSS2, below the
/// workspace root.
const RGSS12_GUEST_EXECUTABLE: &str = "target/release/vkrgss-guest-rgss12";

/// Where the build leaves the guest executable of games of RGSS3, below the workspace root.
const GUEST_EXECUTABLE: &str = "target/release/vkrgss-guest-rgss3";

/// The executables of the package.
pub(crate) const EXECUTABLES: [&str; 3] = [EXECUTABLE, RGSS12_GUEST_EXECUTABLE, GUEST_EXECUTABLE];

/// The files of the package: where each is below the workspace root and where it goes below
/// the directory of the archive. The licence texts are the ones the bundled sources ask to
/// accompany a binary.
const FILES: [(&str, &str); 16] = [
    (EXECUTABLE, "vkrgss"),
    (RGSS12_GUEST_EXECUTABLE, "vkrgss-guest-rgss12"),
    (GUEST_EXECUTABLE, "vkrgss-guest-rgss3"),
    ("README.md", "README.md"),
    ("CHANGELOG.md", "CHANGELOG.md"),
    ("LICENSE", "LICENSE"),
    ("THIRD-PARTY.md", "THIRD-PARTY.md"),
    (
        "third_party/ruby-1.8.7/COPYING",
        "licenses/ruby-1.8.7/COPYING",
    ),
    ("third_party/ruby-1.8.7/GPL", "licenses/ruby-1.8.7/GPL"),
    ("third_party/ruby-1.8.7/LGPL", "licenses/ruby-1.8.7/LGPL"),
    ("third_party/ruby-1.8.7/LEGAL", "licenses/ruby-1.8.7/LEGAL"),
    (
        "third_party/ruby-1.9.2/COPYING",
        "licenses/ruby-1.9.2/COPYING",
    ),
    ("third_party/ruby-1.9.2/GPL", "licenses/ruby-1.9.2/GPL"),
    ("third_party/ruby-1.9.2/LEGAL", "licenses/ruby-1.9.2/LEGAL"),
    (
        "third_party/oniguruma-5.9.6/COPYING",
        "licenses/oniguruma-5.9.6/COPYING",
    ),
    (
        "third_party/core-math/LICENSE",
        "licenses/core-math/LICENSE",
    ),
];

/// The documents and licence texts of the package, which the macOS app and the APK carry too:
/// where each is below the workspace root and where it goes below their directory in it.
pub(crate) fn documents() -> impl Iterator<Item = &'static (&'static str, &'static str)> {
    FILES
        .iter()
        .filter(|(source, _)| !EXECUTABLES.contains(source))
}

/// The target of the package for Linux on the architecture `arch`, or an error that names
/// an architecture without a package.
fn target(arch: &str) -> Result<String> {
    if !ARCHES.contains(&arch) {
        bail!(
            "dist: there is no release package for Linux on {arch}; it is made on {}",
            ARCHES.join(" and ")
        );
    }
    Ok(format!("{arch}-unknown-linux-gnu"))
}

/// The name of the archive's directory for the target `target`, which is the archive's name
/// without its extension. The version is the workspace's, which this crate inherits.
fn package_name(target: &str) -> String {
    format!("vkrgss-{}-{target}", env!("CARGO_PKG_VERSION"))
}

/// Builds the release executables through the cargo executable `cargo` and writes the
/// package under `target/dist/` of `root`.
pub(crate) fn run(cargo: &str, root: &Path) -> Result<()> {
    if !cfg!(target_os = "linux") {
        bail!(
            "dist: the release package is made on Linux only; there is no package for macOS yet \
             (see \"Platforms\" in docs/decisions.md)"
        );
    }
    let target = target(std::env::consts::ARCH)?;
    // The build takes minutes; a document that is missing is reported before it.
    for (source, _) in documents() {
        require(root, source)?;
    }
    let mut cc = Command::new("cc");
    let printed = tool("cc", cc.arg(format!("-print-file-name={CRYPT_ARCHIVE}")))?;
    require_static_crypt(&String::from_utf8_lossy(&printed))?;
    let command_line = format!("cargo {}", BUILD.join(" "));
    eprintln!("dist: running `{command_line}`");
    let status = Command::new(cargo)
        .args(BUILD)
        .env(STATIC_CRYPT.0, STATIC_CRYPT.1)
        .current_dir(root)
        .status()
        .with_context(|| format!("dist: could not start `{command_line}`"))?;
    if !status.success() {
        bail!("dist: `{command_line}` ended with {status}");
    }
    for executable in EXECUTABLES {
        // The messages of `readelf` are parsed, so they are not translated.
        let mut readelf = Command::new("readelf");
        readelf.arg("--dynamic").arg(root.join(executable));
        let dynamic = tool("readelf", readelf.env("LC_ALL", "C"))?;
        let needed = needed_libraries(&String::from_utf8_lossy(&dynamic));
        eprintln!("dist: `{executable}` needs {}", needed.join(", "));
        refuse_shared_crypt_in(executable, &needed)?;
    }
    let archive = package(root, &root.join("target/dist"), &target)?;
    eprintln!("dist: wrote {} and its .sha256", archive.display());
    Ok(())
}

/// The file `source` below `root`, or an error that names it when it does not exist.
fn require(root: &Path, source: &str) -> Result<PathBuf> {
    let path = root.join(source);
    if !path.is_file() {
        bail!("dist: `{source}` is missing");
    }
    Ok(path)
}

/// Checks what `cc -print-file-name=libcrypt.a` printed: the path of the library when the
/// compiler finds it, and the bare name when it does not.
fn require_static_crypt(printed: &str) -> Result<()> {
    if Path::new(printed.trim()).is_absolute() {
        return Ok(());
    }
    bail!(
        "dist: the static library `{CRYPT_ARCHIVE}` is missing; it is in the package \
         `libcrypt-dev` on Debian and Ubuntu and `libxcrypt-static` on Fedora"
    );
}

/// The names of the needed libraries in a dynamic section as `readelf --dynamic` prints it:
/// `0x... (NEEDED)  Shared library: [libc.so.6]`.
fn needed_libraries(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| {
            let (_, rest) = line.split_once('[')?;
            let (name, _) = rest.split_once(']')?;
            Some(name.to_owned())
        })
        .collect()
}

/// Fails when one of the needed libraries is a libcrypt, and names it.
fn refuse_shared_crypt(needed: &[String]) -> Result<()> {
    if let Some(name) = needed.iter().find(|name| name.starts_with("libcrypt.so")) {
        bail!(
            "dist: the executable needs `{name}` at run time; libcrypt must be linked statically"
        );
    }
    Ok(())
}

/// [`refuse_shared_crypt`] for the executable `executable`, which the error names.
fn refuse_shared_crypt_in(executable: &str, needed: &[String]) -> Result<()> {
    refuse_shared_crypt(needed).map_err(|error| anyhow!("{error} (`{executable}`)"))
}

/// Copies the files of the package for the target `target` from `root` into a directory
/// below `dist`, packs that directory and writes the checksum. Returns the path of the
/// archive.
fn package(root: &Path, dist: &Path, target: &str) -> Result<PathBuf> {
    let name = package_name(target);
    let staged = dist.join(&name);
    if staged.exists() {
        fs::remove_dir_all(&staged)
            .with_context(|| format!("dist: could not remove {}", staged.display()))?;
    }
    for (source, destination) in FILES {
        let from = require(root, source)?;
        let to = staged.join(destination);
        let write = || -> std::io::Result<()> {
            fs::create_dir_all(to.parent().expect("a file below the package directory"))?;
            fs::copy(&from, &to)?;
            let mode = if EXECUTABLES.contains(&source) {
                0o755
            } else {
                0o644
            };
            fs::set_permissions(&to, fs::Permissions::from_mode(mode))
        };
        write().with_context(|| format!("dist: could not write {}", to.display()))?;
    }

    // Sorted entries with a fixed time, owner and mode, and no time in the gzip header: two
    // runs on the same source differ only in the executable.
    let archive_name = format!("{name}.tar.gz");
    let mut tar = Command::new("tar");
    tar.args([
        "--create",
        "--file",
        &archive_name,
        "--sort=name",
        "--mtime=@0",
        "--owner=0",
        "--group=0",
        "--numeric-owner",
        "--mode=u=rwX,go=rX",
        "--use-compress-program=gzip -n",
        &name,
    ]);
    tool("tar", tar.current_dir(dist))?;

    let mut sha256sum = Command::new("sha256sum");
    let checksum = tool("sha256sum", sha256sum.arg(&archive_name).current_dir(dist))?;
    let checksum_file = dist.join(format!("{archive_name}.sha256"));
    fs::write(&checksum_file, checksum)
        .with_context(|| format!("dist: could not write {}", checksum_file.display()))?;
    Ok(dist.join(archive_name))
}

/// Runs the tool `name` and returns what it printed; a tool that is not installed or fails
/// is an error that names it.
fn tool(name: &str, command: &mut Command) -> Result<Vec<u8>> {
    let output = command
        .output()
        .with_context(|| format!("dist: could not start `{name}`"))?;
    if !output.status.success() {
        bail!(
            "dist: `{name}` ended with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The guest executables of the package.
    const GUEST_EXECUTABLES: [&str; 2] = [RGSS12_GUEST_EXECUTABLE, GUEST_EXECUTABLE];

    /// A directory with every file of the package, each holding its own path.
    fn source_tree() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for (source, _) in FILES {
            let path = root.path().join(source);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, source).unwrap();
        }
        root
    }

    /// The entries of the archive as `tar` lists them: mode and name.
    #[cfg(target_os = "linux")]
    fn entries(archive: &Path) -> Vec<(String, String)> {
        let mut tar = Command::new("tar");
        let listing = tool("tar", tar.arg("-tvzf").arg(archive)).unwrap();
        String::from_utf8(listing)
            .unwrap()
            .lines()
            .map(|line| {
                let mut words = line.split_whitespace();
                let mode = words.next().unwrap().to_owned();
                (mode, words.next_back().unwrap().to_owned())
            })
            .collect()
    }

    // Kept to Linux, as the command is: the archive is written with options of GNU tar.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_archive_holds_one_directory_with_the_files_of_the_list() {
        // Scenarios "Package" and "Package on aarch64".
        for arch in ARCHES {
            let root = source_tree();
            let dist = root.path().join("target/dist");
            let archive = package(root.path(), &dist, &target(arch).unwrap()).unwrap();

            let name = format!(
                "vkrgss-{}-{arch}-unknown-linux-gnu",
                env!("CARGO_PKG_VERSION")
            );
            assert_eq!(archive, dist.join(format!("{name}.tar.gz")));
            assert_eq!(entries(&archive), expected_entries(&name), "{arch}");
        }
    }

    /// The entries of the archive whose directory is `name`, as [`entries`] lists them.
    #[cfg(target_os = "linux")]
    fn expected_entries(name: &str) -> Vec<(String, String)> {
        [
            ("drwxr-xr-x", ""),
            ("-rw-r--r--", "CHANGELOG.md"),
            ("-rw-r--r--", "LICENSE"),
            ("-rw-r--r--", "README.md"),
            ("-rw-r--r--", "THIRD-PARTY.md"),
            ("drwxr-xr-x", "licenses/"),
            ("drwxr-xr-x", "licenses/core-math/"),
            ("-rw-r--r--", "licenses/core-math/LICENSE"),
            ("drwxr-xr-x", "licenses/oniguruma-5.9.6/"),
            ("-rw-r--r--", "licenses/oniguruma-5.9.6/COPYING"),
            ("drwxr-xr-x", "licenses/ruby-1.8.7/"),
            ("-rw-r--r--", "licenses/ruby-1.8.7/COPYING"),
            ("-rw-r--r--", "licenses/ruby-1.8.7/GPL"),
            ("-rw-r--r--", "licenses/ruby-1.8.7/LEGAL"),
            ("-rw-r--r--", "licenses/ruby-1.8.7/LGPL"),
            ("drwxr-xr-x", "licenses/ruby-1.9.2/"),
            ("-rw-r--r--", "licenses/ruby-1.9.2/COPYING"),
            ("-rw-r--r--", "licenses/ruby-1.9.2/GPL"),
            ("-rw-r--r--", "licenses/ruby-1.9.2/LEGAL"),
            ("-rwxr-xr-x", "vkrgss"),
            ("-rwxr-xr-x", "vkrgss-guest-rgss12"),
            ("-rwxr-xr-x", "vkrgss-guest-rgss3"),
        ]
        .map(|(mode, path)| (mode.to_owned(), format!("{name}/{path}")))
        .to_vec()
    }

    #[test]
    fn the_target_is_that_of_the_architecture_and_others_are_refused() {
        assert_eq!(target("x86_64").unwrap(), "x86_64-unknown-linux-gnu");
        assert_eq!(target("aarch64").unwrap(), "aarch64-unknown-linux-gnu");
        let error = target("riscv64").unwrap_err().to_string();
        assert_eq!(
            error,
            "dist: there is no release package for Linux on riscv64; it is made on x86_64 and \
             aarch64"
        );
    }

    // Kept to Linux, as the command is: the archive is written with options of GNU tar.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_checksum_file_is_accepted_by_sha256sum_and_a_second_run_gives_the_same_archive() {
        let root = source_tree();
        let dist = root.path().join("target/dist");
        let target = target(std::env::consts::ARCH).unwrap();
        let archive = package(root.path(), &dist, &target).unwrap();
        let first = fs::read(&archive).unwrap();

        let mut check = Command::new("sha256sum");
        let checksum_file = format!("{}.tar.gz.sha256", package_name(&target));
        tool(
            "sha256sum",
            check.args(["-c", &checksum_file]).current_dir(&dist),
        )
        .unwrap();

        package(root.path(), &dist, &target).unwrap();
        assert_eq!(fs::read(&archive).unwrap(), first);
    }

    #[test]
    fn a_missing_file_fails_the_command_with_its_name() {
        for (missing, _) in FILES {
            let root = source_tree();
            fs::remove_file(root.path().join(missing)).unwrap();
            let dist = root.path().join("target/dist");
            let error = package(root.path(), &dist, "x86_64-unknown-linux-gnu")
                .unwrap_err()
                .to_string();
            assert_eq!(error, format!("dist: `{missing}` is missing"));
        }
    }

    #[test]
    fn a_needed_libcrypt_fails_the_command_with_its_name() {
        let dynamic = "
Dynamic section at offset 0x1f3a2d0 contains 33 entries:
  Tag        Type                         Name/Value
 0x0000000000000001 (NEEDED)             Shared library: [libcrypt.so.1]
 0x0000000000000001 (NEEDED)             Shared library: [libm.so.6]
 0x0000000000000001 (NEEDED)             Shared library: [libc.so.6]
 0x000000000000000c (INIT)               0x1a9000
";
        let needed = needed_libraries(dynamic);
        assert_eq!(needed, ["libcrypt.so.1", "libm.so.6", "libc.so.6"]);
        let error = refuse_shared_crypt(&needed).unwrap_err().to_string();
        assert_eq!(
            error,
            "dist: the executable needs `libcrypt.so.1` at run time; libcrypt must be linked \
             statically"
        );
        refuse_shared_crypt(&needed[1..]).unwrap();
    }

    /// Scenario "Shared libcrypt in the guest executable", for each guest executable.
    #[test]
    fn a_needed_libcrypt_of_a_guest_executable_is_named_with_it() {
        let needed = ["libcrypt.so.1".to_owned(), "libc.so.6".to_owned()];
        for (executable, name) in GUEST_EXECUTABLES.iter().zip(["rgss12", "rgss3"]) {
            let error = refuse_shared_crypt_in(executable, &needed)
                .unwrap_err()
                .to_string();
            assert!(error.contains("libcrypt.so.1"), "{error}");
            assert!(error.contains(&format!("vkrgss-guest-{name}`")), "{error}");
            refuse_shared_crypt_in(executable, &needed[1..]).unwrap();
        }
    }

    /// Scenario "Missing guest executable", for each guest executable.
    #[test]
    fn a_tree_without_a_guest_executable_fails_naming_it() {
        for (executable, name) in GUEST_EXECUTABLES.iter().zip(["rgss12", "rgss3"]) {
            let root = source_tree();
            fs::remove_file(root.path().join(executable)).unwrap();
            let dist = root.path().join("target/dist");
            let error = package(root.path(), &dist, "x86_64-unknown-linux-gnu")
                .unwrap_err()
                .to_string();
            assert_eq!(
                error,
                format!("dist: `target/release/vkrgss-guest-{name}` is missing")
            );
        }
    }

    #[test]
    fn a_missing_static_library_is_named_with_its_packages() {
        // The compiler prints the bare name when it does not find the file.
        let error = require_static_crypt("libcrypt.a\n").unwrap_err();
        assert_eq!(
            error.to_string(),
            "dist: the static library `libcrypt.a` is missing; it is in the package \
             `libcrypt-dev` on Debian and Ubuntu and `libxcrypt-static` on Fedora"
        );
        require_static_crypt("/usr/lib/x86_64-linux-gnu/libcrypt.a\n").unwrap();
    }

    // On Linux only: elsewhere the command stops before, as the next test checks.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_missing_document_is_reported_before_the_build() {
        let root = source_tree();
        fs::remove_file(root.path().join("LICENSE")).unwrap();
        // A cargo that would fail differently if it were started.
        let error = run("/nonexistent/cargo", root.path()).unwrap_err();
        assert_eq!(error.to_string(), "dist: `LICENSE` is missing");
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn the_command_says_that_the_package_is_made_on_linux_only() {
        let root = source_tree();
        // A cargo that would fail differently if it were started.
        let error = run("/nonexistent/cargo", root.path()).unwrap_err();
        assert!(error.to_string().contains("made on Linux only"), "{error}");
    }
}
