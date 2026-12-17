"""Stage the native plugin and its companion help into one ZIP."""
from pathlib import Path
import json
import platform
import sys
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parents[1]
NATIVE = {"Windows": "nodes_process_plugin.dll", "Darwin": "libnodes_process_plugin.dylib",
          "Linux": "libnodes_process_plugin.so"}
MACHINE = {"AMD64": "x64", "x86_64": "x64", "aarch64": "arm64", "arm64": "arm64"}


def main():
    system = platform.system()
    binary = ROOT / "target" / "plugin" / NATIVE[system]
    resources = ROOT / "plugin-help" / "builtin.process"
    index = json.loads((resources / "manifest.json").read_text(encoding="utf-8"))
    assert index["pluginVersion"] == "0.1.3", "Update the resource manifest and package version together"
    out = ROOT / "dist" / (
        f"nodeflow-plugin-process-{index['pluginVersion']}-{system.lower()}-{MACHINE[platform.machine()]}.zip"
    )
    out.parent.mkdir(exist_ok=True)
    temp = out.with_suffix(".zip.tmp")
    with ZipFile(temp, "w", compression=ZIP_DEFLATED) as archive:
        archive.write(binary, binary.name)
        for group in ("docs", "examples"):
            assert {entry["language"] for entry in index[group]} == {"zh", "en"}
        files = {"manifest.json", *(entry["path"] for group in ("docs", "examples") for entry in index[group])}
        for relative in sorted(files):
            path = resources / relative
            assert path.resolve().is_relative_to(resources.resolve())
            assert not path.is_symlink()
            archive.write(path, (Path("plugin-help") / "builtin.process" / relative).as_posix())
    temp.replace(out)
    print(out)


if __name__ == "__main__":
    main()
