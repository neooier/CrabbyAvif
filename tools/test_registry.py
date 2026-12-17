# SPDX-License-Identifier: Apache-2.0

"""Install the output of cargo package --workspace from a temporary file registry."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def main(work, defaults):
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT
    ))
    packages = Path(metadata["target_directory"]) / "package"
    index = work / "index"
    index.mkdir()
    (index / "config.json").write_text(json.dumps({
        "dl": packages.as_uri() + "/{crate}-{version}.crate"
    }))
    members = {p["name"]: p["version"] for p in metadata["packages"]}
    for name, version in members.items():
        # Read Cargo's staging index. The archives themselves are never changed.
        path = Path(name[:2], name[2:4], name)
        entry = json.loads((packages / "tmp-registry/index" / path).read_bytes())
        archive = packages / f"{name}-{version}.crate"
        if hashlib.sha256(archive.read_bytes()).hexdigest() != entry["cksum"]:
            raise ValueError(f"Stale package for {name}. Run cargo package --workspace again.")
        # Sibling dependencies now live on this registry. Keep external ones on crates.io.
        for dep in entry["deps"]:
            if (dep.get("package") or dep["name"]) in members:
                dep["registry"] = None
        (index / path).parent.mkdir(parents=True, exist_ok=True)
        (index / path).write_text(json.dumps(entry) + "\n")

    def git(*args):
        subprocess.run(["git", *args], cwd=index, check=True)

    git("init", "-q")
    git("-c", "core.autocrlf=false", "add", ".")
    git("-c", "user.name=Local test", "-c", "user.email=test@example.invalid",
        "commit", "--no-gpg-sign", "-qm", "Stage packages")

    (work / ".cargo").mkdir()
    (work / ".cargo/config.toml").write_text(
        f'[registries.staging]\nindex = "{index.as_uri()}"\n'
    )
    (work / "Cargo.toml").write_text(f"""[package]
name = "registry-smoke"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies.crabby-avif]
version = "={members['crabby-avif']}"
registry = "staging"
default-features = {str(defaults).lower()}
features = ["dav1d"]
""")
    (work / "src").mkdir()
    (work / "src/main.rs").write_text("""fn main() {
    let mut decoder = crabby_avif::decoder::Decoder::default();
    decoder.set_io_vec(std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap());
    decoder.parse().unwrap();
    assert_eq!(decoder.image_count(), 5);
    for _ in 0..5 {
        decoder.next_image().unwrap();
    }
    println!("Decoded all five frames from the packaged library.");
}
""")
    sample = ROOT / "tests/data/colors-animated-8bpc.avif"
    subprocess.run(["cargo", "run", "--", sample], cwd=work, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--defaults", action="store_true", help="also enable the default features")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        main(Path(tmp), args.defaults)
