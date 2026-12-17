import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class InstallJapaneseDictTests(unittest.TestCase):
    def test_existing_dictionary_is_merged_in_sorted_order(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "data/dicts"
            source.mkdir(parents=True)
            for name in ("base", "extra", "tech", "en"):
                (source / f"feibai.{name}.dict.yaml").write_text("---\n...\n", encoding="utf-8")
            (source / "feibai.ja.dict.tsv").write_text(
                "# license\nあ\t亜\t200\nき\t木\t100\n", encoding="utf-8"
            )
            (source / "MOZC-LICENSE.txt").write_text("test license\n", encoding="utf-8")
            (root / "data/feibai.svg").write_text("<svg/>\n", encoding="utf-8")
            (root / "data/feibai.xml").write_text(
                "<exec>feibai</exec><icon></icon>\n", encoding="utf-8"
            )
            binary = root / "target/release/feibai"
            binary.parent.mkdir(parents=True)
            binary.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            binary.chmod(0o755)
            commands = root / "commands"
            commands.mkdir()
            for name, result in (("cargo", 0), ("sudo", 1), ("ibus", 1)):
                command = commands / name
                command.write_text(f"#!/bin/sh\nexit {result}\n", encoding="utf-8")
                command.chmod(0o755)
            config = root / "config/feibai"
            config.mkdir(parents=True)
            destination = config / "feibai.ja.dict.tsv"
            destination.write_text("# license\nあ\t亜\t50\nに\t二\t300\n", encoding="utf-8")
            env = {
                **os.environ,
                "HOME": str(root),
                "XDG_CONFIG_HOME": str(root / "config"),
                "INSTALL_BIN": str(root / "bin"),
                "PATH": f"{commands}:/usr/bin:/bin",
                "XDG_CURRENT_DESKTOP": "",
                "XDG_SESSION_TYPE": "",
                "WAYLAND_DISPLAY": "",
            }
            script = Path(__file__).resolve().parent.parent / "install.sh"
            subprocess.run(
                ["bash", str(script), "--from-source"],
                cwd=root, env=env, check=True, capture_output=True, text=True,
            )
            self.assertEqual(
                destination.read_text(encoding="utf-8").splitlines(),
                ["# license", "あ\t亜\t50", "き\t木\t100", "に\t二\t300"],
            )


if __name__ == "__main__":
    unittest.main()
