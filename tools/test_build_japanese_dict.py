from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class BuildJapaneseDictTests(unittest.TestCase):
    def test_sorts_deduplicates_and_accepts_optional_attributes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "dictionary00.txt").write_text(
                "にほん\t1\t2\t500\t日本\n"
                "あい\t1\t2\t200\t愛\tSPELLING_CORRECTION\n"
                "にほん\t3\t4\t100\t日本\n",
                encoding="utf-8",
            )
            output = root / "japanese.tsv"
            subprocess.run(
                [sys.executable, str(Path(__file__).with_name("build_japanese_dict.py")),
                 str(root), str(output)],
                check=True,
            )
            self.assertEqual(
                output.read_text(encoding="utf-8").splitlines()[1:],
                ["あい\t愛\t200", "にほん\t日本\t100"],
            )

    def test_rejects_missing_input(self):
        with tempfile.TemporaryDirectory() as directory:
            result = subprocess.run(
                [sys.executable, str(Path(__file__).with_name("build_japanese_dict.py")),
                 directory, str(Path(directory) / "output.tsv")],
                capture_output=True,
            )
            self.assertNotEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()
