import csv
import importlib.util
import subprocess
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]


def load_downloader(root):
    destination = root / "benchmarks/scripts/download_data.py"
    destination.parent.mkdir(parents=True)
    destination.write_bytes((ROOT / "benchmarks/scripts/download_data.py").read_bytes())
    spec = importlib.util.spec_from_file_location("download_data_under_test", destination)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def entry(kind, dataset="quast", mate="1"):
    return {
        "kind": kind,
        "dataset": dataset,
        "mate": mate if kind == "fastq" else "-",
        "path": f"benchmarks/{kind}/{dataset}/input.gz",
        "url": "https://example.test/input.gz",
        "md5": "",
    }


class DownloadDataTest(unittest.TestCase):
    def test_tools_only_does_not_require_reads(self):
        with tempfile.TemporaryDirectory() as temporary:
            module = load_downloader(Path(temporary))
            module.MANIFEST.parent.mkdir(parents=True, exist_ok=True)
            with module.MANIFEST.open("w", newline="") as handle:
                writer = csv.DictWriter(handle, fieldnames=list(entry("quast")), delimiter="\t")
                writer.writeheader()
                writer.writerow(entry("quast"))
            calls = []
            module.download = lambda item: calls.append((item["kind"], item["dataset"])) or (0, "", "")
            module.extract_quast = lambda archive: None
            module.setup_python_tools = lambda: calls.append(("setup", ""))
            try:
                with mock.patch.object(sys, "argv", ["download_data.py", "--tools-only"]):
                    module.main()
            except Exception as error:
                self.fail(f"tools-only mode failed: {error}")
            self.assertEqual(calls, [("quast", "quast"), ("setup", "")])

    def test_default_mode_preserves_full_download(self):
        with tempfile.TemporaryDirectory() as temporary:
            module = load_downloader(Path(temporary))
            entries = [entry("quast")]
            for dataset in ("ecoli", "yeast", "arabidopsis", "drosophila"):
                entries.extend((entry("fastq", dataset, "1"), entry("fastq", dataset, "2"), entry("reference", dataset)))
            module.MANIFEST.parent.mkdir(parents=True, exist_ok=True)
            with module.MANIFEST.open("w", newline="") as handle:
                writer = csv.DictWriter(handle, fieldnames=list(entries[0]), delimiter="\t")
                writer.writeheader()
                writer.writerows(entries)
            downloaded = []
            validated = []

            def fake_download(item):
                downloaded.append(item)
                return 0, "", ""

            def fake_pair(first, second):
                dataset = first.parent.name
                validated.append(dataset)
                return [
                    {"records": 1, "bases": 4, "min_length": 4, "max_length": 4},
                    {"records": 1, "bases": 4, "min_length": 4, "max_length": 4},
                ]

            module.download = fake_download
            module.extract_quast = lambda archive: None
            module.setup_python_tools = lambda: None
            module.validate_pair = fake_pair
            module.reference_stats = lambda path: (1, 4)
            with mock.patch.object(sys, "argv", ["download_data.py"]):
                module.main()
            self.assertEqual(len(downloaded), len(entries))
            self.assertEqual(validated, ["ecoli", "yeast", "arabidopsis", "drosophila"])
            self.assertTrue(module.REPORT.is_file())
            self.assertFalse(any(line.endswith("\t") for line in module.REPORT.read_text().splitlines()))

    def test_tools_only_uses_cached_components(self):
        with tempfile.TemporaryDirectory() as temporary:
            module = load_downloader(Path(temporary))
            python = module.ROOT / "benchmarks/tools/venv/bin/python"
            python.parent.mkdir(parents=True)
            python.write_text("")
            quast = module.ROOT / "benchmarks/tools/quast-5.3.0/quast.py"
            quast.parent.mkdir(parents=True)
            quast.write_text("")
            minimap = module.ROOT / "benchmarks/tools/quast-5.3.0/quast_libs/minimap2/minimap2"
            minimap.parent.mkdir(parents=True)
            minimap.write_text("")
            commands = []

            def cached_run(command, **kwargs):
                commands.append(command)
                if command[1:] == ["-m", "pip", "show", "setuptools"]:
                    return subprocess.CompletedProcess(command, 0, "Name: setuptools\nVersion: 80.9.0\n", "")
                if command[1:] == [str(quast), "--version"]:
                    return subprocess.CompletedProcess(command, 0, "QUAST v5.3.0\n", "")
                raise AssertionError(f"unexpected installation or build command: {command}")

            with mock.patch.object(module.subprocess, "run", cached_run):
                module.setup_python_tools()
            self.assertEqual(len(commands), 2)

    def test_incomplete_quast_is_reextracted(self):
        with tempfile.TemporaryDirectory() as temporary:
            module = load_downloader(Path(temporary))
            payload = module.ROOT / "payload/quast-5.3.0"
            (payload / "quast_libs/minimap2").mkdir(parents=True)
            (payload / "quast.py").write_text("quast")
            (payload / "quast_libs/minimap2/Makefile").write_text("all:\n")
            archive = module.ROOT / "quast-5.3.0.tar.gz"
            with tarfile.open(archive, "w:gz") as bundle:
                bundle.add(payload, arcname="quast-5.3.0")
            target = module.ROOT / "benchmarks/tools/quast-5.3.0"
            target.mkdir(parents=True)
            (target / "quast.py").write_text("stale")
            module.extract_quast(archive)
            self.assertEqual((target / "quast.py").read_text(), "quast")
            self.assertTrue((target / "quast_libs/minimap2/Makefile").is_file())
            self.assertFalse(target.with_name(target.name + ".tmp").exists())
            self.assertFalse(target.with_name(target.name + ".backup").exists())

    def test_complete_quast_skips_archive_download(self):
        with tempfile.TemporaryDirectory() as temporary:
            module = load_downloader(Path(temporary))
            module.MANIFEST.parent.mkdir(parents=True, exist_ok=True)
            with module.MANIFEST.open("w", newline="") as handle:
                writer = csv.DictWriter(handle, fieldnames=list(entry("quast")), delimiter="\t")
                writer.writeheader()
                writer.writerow(entry("quast"))
            target = module.ROOT / "benchmarks/tools/quast-5.3.0"
            (target / "quast_libs/minimap2").mkdir(parents=True)
            (target / "quast.py").write_text("quast")
            (target / "quast_libs/minimap2/Makefile").write_text("all:\n")
            module.download = lambda item: self.fail("archive download was not needed")
            module.setup_python_tools = lambda: None
            with mock.patch.object(sys, "argv", ["download_data.py", "--tools-only"]):
                module.main()


if __name__ == "__main__":
    unittest.main()
