#!/usr/bin/env python3
"""Package the Android ABI-4 library as a Horizon native-mod bundle."""

import json
from pathlib import Path
import re
import subprocess
import sys
import zipfile


TARGET = "aarch64-linux-android"
LIBRARY_PATH = f"bin/{TARGET}/libsunset.so"


def dependency_files(root: Path, mod_id: str) -> tuple[dict[str, bytes], str]:
    result = subprocess.run(
        [
            "cargo",
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--manifest-path",
            str(root / "Cargo.toml"),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    metadata = json.loads(result.stdout)
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    root_id = metadata["workspace_members"][0]
    pending = [root_id]
    included = set()
    while pending:
        package_id = pending.pop()
        if package_id in included:
            continue
        included.add(package_id)
        pending.extend(
            dependency["pkg"] for dependency in nodes[package_id]["deps"]
        )

    files = {}
    notices = [
        "# Third-party notices",
        "",
        "Horizon SDK source: https://github.com/Rayan-XOO/horizon at "
        "82b5f29c715321600305db6f025c49e2a1e6fda5.",
        "",
    ]
    for package_id in sorted(included):
        package = packages[package_id]
        if package_id == root_id:
            continue
        name = package["name"]
        version = package["version"]
        notices.append(f"- `{name} {version}`: {package.get('license') or 'license not declared'}")
        manifest_dir = Path(package["manifest_path"]).parent
        candidates = [
            path
            for path in manifest_dir.iterdir()
            if path.is_file()
            and path.name.lower().startswith(("license", "copying", "notice"))
        ]
        if name == "horizon-mod-sdk":
            repository_root = manifest_dir.parent.parent
            sdk_license = repository_root / "LICENSES" / "MIT.txt"
            if sdk_license.is_file():
                candidates.append(sdk_license)
        for path in sorted(set(candidates)):
            archive_path = (
                f"mixins/{mod_id}/LICENSE-{name}-{version}-{path.name}"
            )
            files[archive_path] = path.read_bytes()
    notices.append("")
    return files, "\n".join(notices)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: package.py LIBRARY.so OUTPUT.hnmod", file=sys.stderr)
        return 2

    library = Path(sys.argv[1]).resolve()
    output = Path(sys.argv[2]).resolve()
    if output.suffix != ".hnmod":
        print("native Android mods must use the .hnmod extension", file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parent
    required = [root / "horizon-native.json"]
    missing = [path for path in [*required, library] if not path.is_file()]
    if missing:
        for path in missing:
            print(f"required package file is missing: {path}", file=sys.stderr)
        return 1

    manifest = json.loads((root / "horizon-native.json").read_text(encoding="utf-8"))
    mod_id = manifest["id"]
    if not isinstance(mod_id, str) or re.fullmatch(r"[a-z0-9_]{1,64}", mod_id) is None:
        print("native mod id must be 1-64 lowercase letters, digits, or underscores", file=sys.stderr)
        return 1
    manifest["binaries"] = {TARGET: LIBRARY_PATH}
    dependency_licenses, notices = dependency_files(root, mod_id)
    source_prefix = f"mixins/{mod_id}"
    files = {
        "horizon-native.json": (json.dumps(manifest, indent=2) + "\n").encode(),
        LIBRARY_PATH: library.read_bytes(),
        f"{source_prefix}/NOTICE-THIRD_PARTY.md": notices.encode(),
        f"{source_prefix}/LICENSE": (root.parents[1] / "LICENSE").read_bytes(),
        **dependency_licenses,
    }

    output.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(output, "w") as archive:
        for name, data in sorted(files.items()):
            info = zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            archive.writestr(info, data)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
