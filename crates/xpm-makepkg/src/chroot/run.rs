//! Running makepkg inside the disposable root and collecting artifacts.

use super::*;

pub(super) fn run_makepkg(work: &Path, options: &BuildOptions) -> BuildResult<()> {
    let root = work.join("root");
    let makepkg = makepkg_line(options);
    let environment = makepkg_environment(options);
    let command = format!("cd /build && {environment} {makepkg}");
    tracing::info!(chroot = %root.display(), "building in clean chroot");
    let status = root_command("arch-chroot")
        .arg(&root)
        .args(["runuser", "-u", "build", "--", "bash", "-lc", &command])
        .status()
        .map_err(|err| BuildError::Command(format!("arch-chroot: {err}")))?;
    if !status.success() {
        return Err(BuildError::Command(format!(
            "clean chroot build exited with status {:?}",
            status.code()
        )));
    }
    Ok(())
}

pub(super) fn makepkg_line(options: &BuildOptions) -> String {
    let mut makepkg = String::from("makepkg --noconfirm --cleanbuild --force --noprogressbar");
    if options.chroot_nodeps {
        makepkg.push_str(" --nodeps");
    }
    if !options.run_checks {
        makepkg.push_str(" --nocheck");
    }
    for arg in &options.extra_args {
        makepkg.push(' ');
        makepkg.push_str(&shell_quote(arg));
    }
    makepkg
}

/// Choose build parallelism from available RAM so small VMs do not OOM while
/// compiling large Rust/C++ packages. `XPM_BUILD_JOBS` overrides the heuristic.
pub(super) fn build_jobs() -> usize {
    if let Ok(value) = std::env::var("XPM_BUILD_JOBS") {
        if let Ok(jobs) = value.parse::<usize>() {
            if jobs > 0 {
                return jobs;
            }
        }
    }
    let mem_mb = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|text| {
            text.lines()
                .find(|line| line.starts_with("MemTotal:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|kb| kb.parse::<u64>().ok())
        })
        .map(|kb| kb / 1024)
        .unwrap_or(0);
    let cpus = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(2);
    if mem_mb > 0 && mem_mb < 10 * 1024 {
        1
    } else if mem_mb > 0 && mem_mb < 16 * 1024 {
        cpus.min(4)
    } else {
        cpus.min(8)
    }
}

pub(super) fn makepkg_environment(options: &BuildOptions) -> String {
    let jobs = build_jobs();
    let mut environment = String::from(
        "env -u LDFLAGS -u CFLAGS -u CXXFLAGS HOME=/home/build \
         PACMAN=/usr/local/bin/pacman PKGDEST=/pkgdest PKGEXT=.pkg.tar.zst",
    );
    environment.push_str(&format!(
        " MAKEFLAGS=-j{jobs} CARGO_BUILD_JOBS={jobs} CMAKE_BUILD_PARALLEL_LEVEL={jobs}"
    ));
    if options.srcdest.is_some() {
        environment.push_str(" SRCDEST=/srcdest SRCPKGDEST=/srcdest");
    }
    if options.builddir.is_some() {
        environment.push_str(" BUILDDIR=/builddir");
    }
    environment
}

pub(super) fn collect_chroot_artifacts(
    work: &Path,
    options: &BuildOptions,
    artifact_uid: u32,
) -> BuildResult<Vec<BuiltPackage>> {
    let pkgdest = work.join("root/pkgdest");
    fs::create_dir_all(&options.pkgdest).map_err(|source| BuildError::Io {
        path: options.pkgdest.display().to_string(),
        source,
    })?;
    let entries = match fs::read_dir(&pkgdest) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(BuildError::Io {
                path: pkgdest.display().to_string(),
                source,
            });
        }
    };
    for entry in entries.flatten() {
        let source = entry.path();
        let Some(name) = source.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !name.ends_with(".pkg.tar.zst") {
            continue;
        }
        let dest = options.pkgdest.join(name);
        fs::copy(&source, &dest).map_err(|source_error| BuildError::Io {
            path: dest.display().to_string(),
            source: source_error,
        })?;
        let _ = root_command("chown")
            .arg(format!("{artifact_uid}:{artifact_uid}"))
            .arg(&dest)
            .status();
    }
    let packages = collect_packages(&options.pkgdest, None)?;
    Ok(packages)
}
