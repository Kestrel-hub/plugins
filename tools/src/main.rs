//! Native workspace tasks. Only reviewed development checkouts should run Cargo.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::Path,
    process::{Command, Stdio},
};
use toml_edit::DocumentMut;

fn valid(name: &str) -> bool {
    name.len() <= 32
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn cargo(args: &[&str]) -> Result<()> {
    let status = Command::new("cargo")
        .args(args)
        .stdout(Stdio::null())
        .status()?;
    ensure!(status.success(), "cargo {} failed", args[0]);
    Ok(())
}

fn generate(name: &str) -> Result<()> {
    ensure!(
        valid(name) && !matches!(name, "dist" | "target"),
        "invalid or reserved name"
    );
    let original = fs::read_to_string("Cargo.toml")?;
    let lock = fs::read("Cargo.lock")?;
    let mut doc = original.parse::<DocumentMut>()?;
    let members = doc["workspace"]["members"]
        .as_array_mut()
        .context("expected workspace members")?;
    ensure!(
        !members.iter().any(|v| v.as_str() == Some(name)),
        "already registered"
    );
    members.push(name);
    let dest = Path::new(name);
    fs::create_dir(dest).context("cannot create plugin directory")?;
    let result = (|| -> Result<()> {
        fs::create_dir(dest.join("src"))?;
        for file in ["Cargo.toml", "manifest.json", "src/lib.rs", "README.md"] {
            let source = if file == "Cargo.toml" {
                "Cargo.toml.in"
            } else {
                file
            };
            let template = fs::read_to_string(Path::new("template").join(source))?;
            fs::write(dest.join(file), template.replace("@name@", name))?;
        }
        fs::write("Cargo.toml", doc.to_string())?;
        cargo(&["metadata", "--offline", "--format-version", "1"])
    })();
    if let Err(error) = result {
        fs::write("Cargo.toml", original)?;
        fs::write("Cargo.lock", lock)?;
        fs::remove_dir_all(dest)?;
        return Err(error);
    }
    println!("Created {name}. Run kestrel plugin test {name}");
    Ok(())
}

fn plugins(filter: Option<&str>) -> Result<Vec<(String, String)>> {
    let doc = fs::read_to_string("Cargo.toml")?.parse::<DocumentMut>()?;
    let mut plugins = vec![];
    for member in doc["workspace"]["members"]
        .as_array()
        .context("missing members")?
    {
        let name = member.as_str().context("expected a directory")?;
        if filter.is_some_and(|f| f != name) {
            continue;
        }
        let manifest =
            fs::read_to_string(Path::new(name).join("Cargo.toml"))?.parse::<DocumentMut>()?;
        if !manifest
            .get("lib")
            .and_then(|l| l.get("crate-type"))
            .and_then(|c| c.as_array())
            .is_some_and(|a| a.iter().any(|v| v.as_str() == Some("cdylib")))
        {
            continue;
        }
        let pkg = &manifest["package"];
        ensure!(
            valid(name) && pkg["name"].as_str() == Some(name),
            "invalid plugin directory or package {name}"
        );
        let version = pkg["version"].as_str().context("missing version")?;
        ensure!((1..=32).contains(&version.len()), "invalid version");
        plugins.push((name.to_owned(), version.to_owned()));
    }
    ensure!(!plugins.is_empty(), "no matching plugin");
    plugins.sort();
    Ok(plugins)
}

fn package(filter: Option<&str>) -> Result<()> {
    let packages = plugins(filter)?;
    ensure!(packages.len() <= 24, "catalog exceeds 24 plugins");
    let mut args = vec![
        "build",
        "--locked",
        "--release",
        "--target",
        "wasm32-unknown-unknown",
        "--target-dir",
        "target",
    ];
    for (name, _) in &packages {
        args.extend(["-p", name]);
    }
    cargo(&args)?;
    let out = filter.map_or_else(
        || Path::new("dist").to_owned(),
        |n| Path::new("target/kestrel").join(n),
    );
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let staging = tempfile::tempdir_in(parent)?;
    let mut catalog: Vec<Value> = vec![];
    let mut sums = String::new();
    for (name, version) in packages {
        let wasm = fs::read(format!(
            "target/wasm32-unknown-unknown/release/{}.wasm",
            name.replace('-', "_")
        ))?;
        ensure!(wasm.len() <= 1048576, "{name} exceeds 1 MiB");
        let digest = format!("{:x}", Sha256::digest(&wasm));
        let manual = fs::read_to_string(Path::new(&name).join("README.md"))?;
        let readme = manual.trim();
        ensure!(readme.len() <= 8192, "{name} manual exceeds 8 KiB");
        let mut description: String = readme
            .lines()
            .map(str::trim)
            .find(|s| !s.is_empty() && !s.starts_with('#'))
            .unwrap_or(&name)
            .chars()
            .take(180)
            .collect();
        while description.len() > 300 {
            description.pop();
        }
        fs::write(staging.path().join(format!("{name}.wasm")), wasm)?;
        fs::write(staging.path().join(format!("{name}.md")), readme)?;
        sums.push_str(&format!("{digest}  {name}.wasm\n"));
        catalog.push(json!({"name":name,"version":version,"sha256":digest,"description":description,"readme":readme}));
    }
    let bytes = serde_json::to_vec_pretty(&catalog)?;
    ensure!(bytes.len() <= 32768, "catalog exceeds 32 KiB");
    fs::write(staging.path().join("kestrel.json"), bytes)?;
    fs::write(staging.path().join("SHA256SUMS"), &sums)?;
    if out.exists() {
        fs::remove_dir_all(&out)?;
    }
    fs::rename(staging.path(), &out)?;
    println!("Built in {}\n{sums}", out.display());
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [op, name] if op == "new" => generate(name),
        [op, name] if op == "test" => {
            plugins(Some(name))?;
            ensure!(
                Command::new("cargo")
                    .args(["test", "--locked", "-p", name])
                    .status()?
                    .success(),
                "tests failed"
            );
            Ok(())
        }
        [op, name] if op == "build" => package(Some(name)),
        [op] if op == "build" => package(None),
        _ => bail!("usage: new NAME | test NAME | build [NAME]"),
    }
}
