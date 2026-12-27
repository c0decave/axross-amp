//! What a distribution installs from the source tree (PACKAGING.md): the
//! man page has every option `--help` names, the AppStream metainfo names
//! this version and the desktop entry, and the desktop entry's icon is
//! there.

use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const ID: &str = "io.github.c0decave.axross-amp";

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The `--options` of a text, each once, in order.
fn options(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if &bytes[i..i + 2] == b"--"
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'-')
            && bytes[i + 2].is_ascii_lowercase()
        {
            let end = (i + 2..bytes.len())
                .find(|&j| !(bytes[j].is_ascii_lowercase() || bytes[j] == b'-'))
                .unwrap_or(bytes.len());
            let option = text[i..end].trim_end_matches('-').to_owned();
            if !out.contains(&option) {
                out.push(option);
            }
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

#[test]
fn the_man_page_has_every_option_of_help() {
    // (the `--help` text is in the catalog: `cli.help.*`, English)
    let usage: String = read(&Path::new(ROOT).join("i18n/en.tsv"))
        .lines()
        .filter(|l| l.starts_with("cli.help."))
        .collect::<Vec<_>>()
        .join("\n");
    let usage = usage.as_str();
    let help = options(usage);
    assert!(help.len() >= 5, "{help:?}");
    let man = read(&Path::new(ROOT).join("packaging/linux/axross-amp.1")).replace("\\-", "-");
    let missing: Vec<_> = help.iter().filter(|o| !man.contains(o.as_str())).collect();
    assert!(missing.is_empty(), "not in the man page: {missing:?}");
}

#[test]
fn the_metainfo_names_this_version_and_the_desktop_entry() {
    let text = read(&Path::new(ROOT).join(format!("packaging/linux/{ID}.metainfo.xml")));
    assert!(text.contains(&format!("<id>{ID}</id>")));
    assert!(text.contains(&format!(
        "<launchable type=\"desktop-id\">{ID}.desktop</launchable>"
    )));
    assert!(text.contains("<project_license>Apache-2.0</project_license>"));
    // (the newest release first, and it is this one: a release adds its
    // entry - docs/RELEASING.md)
    let newest = text
        .split("<release version=\"")
        .nth(1)
        .and_then(|r| r.split('"').next())
        .expect("a <release>");
    assert_eq!(newest, env!("CARGO_PKG_VERSION"));
}

/// The desktop entries under packaging/ (not its subfolders).
fn desktop_entries() -> Vec<PathBuf> {
    std::fs::read_dir(Path::new(ROOT).join("packaging"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "desktop"))
        .collect()
}

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn the_desktop_entry_runs_the_program_and_its_icon_is_there() {
    let entries = desktop_entries();
    assert_eq!(entries.len(), 1, "{entries:?}");
    let text = read(&entries[0]);
    let key = |k: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{k}=")))
            .unwrap_or_else(|| panic!("no {k}= in {}", entries[0].display()))
            .to_owned()
    };
    assert!(key("Exec").starts_with("axross-amp "));
    assert_eq!(key("Type"), "Application");
    let icon = format!("{}.svg", key("Icon"));
    let mut files = Vec::new();
    files_under(&Path::new(ROOT).join("packaging"), &mut files);
    assert!(
        files
            .iter()
            .any(|f| f.file_name().is_some_and(|n| n == icon.as_str())),
        "no {icon} under packaging/"
    );
}

#[test]
fn packaging_md_names_the_files_it_installs() {
    let text = read(&Path::new(ROOT).join("PACKAGING.md"));
    let mut named = vec![
        format!("packaging/linux/{ID}.metainfo.xml"),
        "packaging/linux/axross-amp.1".to_owned(),
    ];
    for entry in desktop_entries() {
        named.push(format!(
            "packaging/{}",
            entry.file_name().unwrap().to_string_lossy()
        ));
    }
    for file in named {
        assert!(Path::new(ROOT).join(&file).is_file(), "{file}");
        assert!(text.contains(&file), "PACKAGING.md does not name {file}");
    }
}
