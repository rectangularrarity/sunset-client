import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import tomllib
import unittest
import zipfile


PACKAGE_SCRIPT = Path(__file__).resolve().parents[1] / "package.py"
SPEC = importlib.util.spec_from_file_location("sunset_package", PACKAGE_SCRIPT)
package = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(package)


class PackageTests(unittest.TestCase):
    def test_builds_hnmod_with_android_binary_and_manifest_target(self):
        with tempfile.TemporaryDirectory() as temporary:
            library = Path(temporary) / "libsunset.so"
            output = Path(temporary) / "sunset.hnmod"
            library.write_bytes(b"test-library")
            original_argv = sys.argv
            try:
                sys.argv = [str(PACKAGE_SCRIPT), str(library), str(output)]
                self.assertEqual(package.main(), 0)
            finally:
                sys.argv = original_argv

            with zipfile.ZipFile(output) as archive:
                names = set(archive.namelist())
                self.assertTrue(
                    {
                        "bin/aarch64-linux-android/libsunset.so",
                        "horizon-mod.toml",
                        "horizon-native.json",
                        "THIRD_PARTY_NOTICES.md",
                        "licenses/sunset/LICENSE",
                    }.issubset(names)
                )
                self.assertTrue(
                    any(
                        name.startswith("licenses/horizon-mod-sdk-0.2.0/")
                        for name in names
                    )
                )
                manifest_toml = tomllib.loads(archive.read("horizon-mod.toml").decode())
                self.assertEqual(manifest_toml["api"], "0.2")
                self.assertEqual(manifest_toml["capabilities"], [])
                self.assertEqual(
                    manifest_toml["native"],
                    {
                        "game": "26.3",
                        "horizon": "82b5f29c715321600305db6f025c49e2a1e6fda5",
                        "mixins": "0000000000000000000000000000000000000000",
                    },
                )
                manifest = json.loads(archive.read("horizon-native.json"))
                self.assertEqual(
                    manifest["binaries"],
                    {
                        "aarch64-linux-android":
                            "bin/aarch64-linux-android/libsunset.so"
                    },
                )
                self.assertEqual(
                    archive.read("bin/aarch64-linux-android/libsunset.so"),
                    b"test-library",
                )

    def test_rejects_content_mod_extension_for_native_android_bundle(self):
        original_argv = sys.argv
        try:
            sys.argv = [str(PACKAGE_SCRIPT), "libsunset.so", "sunset.hmod"]
            self.assertEqual(package.main(), 2)
        finally:
            sys.argv = original_argv


if __name__ == "__main__":
    unittest.main()
