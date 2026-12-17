"""Check the ZIP against an isolated NodeFlow host plugin directory."""
import argparse
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import tempfile
from zipfile import ZipFile

from package import NATIVE


def test(cli, host_plugins, zip_path):
    import platform
    system = platform.system()
    native = NATIVE[system]
    stem = ".dll" if system == "Windows" else (".dylib" if system == "Darwin" else ".so")
    prefix = "" if system == "Windows" else "lib"
    expected_kinds = {"process.env.get", "process.command.which", "process.command.exec"}
    with tempfile.TemporaryDirectory(prefix="nodeflow-process-smoke-") as tmp:
        root = Path(tmp)
        plugin_dir = root / "plugins"
        plugin_dir.mkdir()
        for name in ("process_capability", "nodes_values_plugin"):
            path = host_plugins / f"{prefix}{name}{stem}"
            shutil.copy2(path, plugin_dir)
        env = os.environ.copy()
        for name in ("NODEFLOW_DEMO_MESSAGE", "NODEFLOW_PLUGIN_DIR", "NODEFLOW_WORKSPACE_ROOT"):
            env.pop(name, None)

        def invoke(*args, expected_ok=True):
            r = subprocess.run(
                [str(cli), *map(str, args), "--plugins", str(plugin_dir)],
                cwd=root, env=env, capture_output=True, text=True, timeout=25,
            )
            if (r.returncode == 0) != expected_ok:
                raise RuntimeError(f"{args[0]} returned {r.returncode}: {r.stderr.strip()}")
            return r

        def catalog(*policy):
            invoke("manifest", "--output", root / "catalog.json", *policy)
            return json.loads((root / "catalog.json").read_text(encoding="utf-8"))

        def kinds(c):
            return {node["kind"] for node in c["nodes"]}

        before = catalog("--allow", "process")
        assert not (expected_kinds & kinds(before))
        assert "values.source.string" in kinds(before)
        with ZipFile(zip_path) as archive:
            names = archive.namelist()
            assert len(names) == len(set(names))
            assert native in names
            for name in names:
                path = PurePosixPath(name)
                assert not path.is_absolute() and ".." not in path.parts and "\\" not in name
                assert name == native or name.startswith("plugin-help/builtin.process/")
            archive.extractall(plugin_dir)

        after = catalog("--allow", "process")
        assert expected_kinds <= kinds(after)
        [process] = [p for p in after["plugins"] if p["id"] == "builtin.process"]
        assert "process" in process["requires"]
        assert not (expected_kinds & kinds(catalog("--no-capabilities")))
        resources = plugin_dir / "plugin-help" / "builtin.process"
        index = json.loads((resources / "manifest.json").read_text(encoding="utf-8"))
        assert index["pluginId"] == process["id"] and index["pluginVersion"] == process["version"]
        assert {d["language"] for d in index["docs"]} == {"zh", "en"}
        for d in index["docs"]:
            assert (resources / d["path"]).read_text(encoding="utf-8").startswith("# ")
        summary = root / "summary.json"
        for example in index["examples"]:
            workflow = resources / example["path"]
            invoke("validate", workflow, "--allow", "process")
            invoke("run", workflow, "--output", summary, "--allow", "process")
            lookup = json.loads(summary.read_text(encoding="utf-8"))["nodes"]["lookup"]
            assert lookup["value"]["text"] == "demo-unset", lookup
            env["NODEFLOW_DEMO_MESSAGE"] = "standalone-process-ok"
            invoke("run", workflow, "--output", summary, "--allow", "process")
            lookup = json.loads(summary.read_text(encoding="utf-8"))["nodes"]["lookup"]
            assert lookup["value"]["text"] == "standalone-process-ok", lookup
            env.pop("NODEFLOW_DEMO_MESSAGE")
            invoke("validate", workflow, "--no-capabilities", expected_ok=False)
        print("Verified absent/allowed/denied states and both localized workflow variants with real CLI host.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--host-plugins", type=Path, required=True)
    parser.add_argument("--zip", type=Path, required=True, dest="zip_path")
    args = parser.parse_args()
    test(args.cli.resolve(), args.host_plugins.resolve(), args.zip_path.resolve())
