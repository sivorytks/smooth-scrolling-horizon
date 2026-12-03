"""Build a deterministic flat Horizon source package without bundling the SDK."""
import argparse
import hashlib
import os
from pathlib import Path
import tempfile
import tomllib
import zipfile


def package(project: Path, output: Path) -> str:
    manifest = tomllib.loads((project / "horizon-mod.toml").read_text(encoding="utf-8"))
    cargo = tomllib.loads((project / "Cargo.native.toml").read_text(encoding="utf-8"))
    if manifest["version"] != cargo["package"]["version"]:
        raise ValueError("Native Cargo version differs from the mod manifest")
    files = {"Cargo.toml": project / "Cargo.native.toml"}
    for name in ("horizon-mod.toml", "LICENSE", "NOTICE.md", "icon.png"):
        files[name] = project / name
    for path in (project / "src").rglob("*.rs"):
        files[path.relative_to(project).as_posix()] = path
    for hook in manifest["native"]["mixin"]:
        if hook["helper"] not in files:
            raise ValueError(f"Missing mixin helper {hook['helper']}")
    for module in manifest["native"]["module"]:
        if module["source"] not in files:
            raise ValueError(f"Missing injected module {module['source']}")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as work:
        archive = Path(work) / "package.hmod"
        with zipfile.ZipFile(archive, "x") as bundle:
            for name, path in sorted(files.items()):
                if path.resolve() != path or not path.is_file():
                    raise ValueError(f"Expected a regular project file at {path}")
                member = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
                member.create_system = 3
                member.external_attr = 0o100644 << 16
                bundle.writestr(member, path.read_bytes())
        with zipfile.ZipFile(archive) as bundle:
            for name, path in files.items():
                if bundle.read(name) != path.read_bytes():
                    raise ValueError(f"Archive mismatch at {name}")
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        os.link(archive, output)
    return digest


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    print(package(Path(__file__).resolve().parents[1], args.output))
