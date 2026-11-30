"""Keep workflows, shared actions and the Python catalog from drifting apart."""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from cache import CARGO_ENV
from catalog import ROOT, families, msrv_toolchain
from gate import expectations

GITHUB = ROOT / ".github"
HARNESSES = ROOT / "scripts/tests"
PRODUCTION_LICENSE_HOST = "license.beankeeper.govcraft.ai"
# Harnesses that provision a service run setup, which starts a license trial.
PROVISIONING_HARNESSES = (
    "service-lifecycle.py",
    "skill-install-posix.py",
    "skill-install-windows.ps1",
)
# Harnesses that never run setup or a license command.
NON_PROVISIONING_HARNESSES = {
    "prepare-native-keychain.sh": "prepares the credential store only",
    "install-windows.ps1": "installs with -NoService and mocked downloads",
}
COMPILING_WORKFLOWS = ("ci.yml", "packaging.yml", "cache-maintenance.yml", "bump-core-release.yml")


def text(relative: str) -> str:
    return (GITHUB / relative).read_text()


def cache_paths(action: str) -> str:
    match = re.search(r"path: \|\n((?: {10}\S.*\n)+)", text(f"actions/{action}/action.yml"))
    if match is None:
        raise AssertionError(f"{action} has no cache path block")
    return match[1]


class WorkflowConsistencyTests(unittest.TestCase):
    def test_only_the_shared_action_installs_compilers(self):
        for path in GITHUB.rglob("*.yml"):
            contents = path.read_text()
            self.assertNotIn("Swatinem/rust-cache", contents, path)
            if path != GITHUB / "actions/rust-setup/action.yml":
                self.assertNotIn("dtolnay/rust-toolchain", contents, path)

    def test_restore_and_save_use_identical_cache_paths(self):
        self.assertEqual(cache_paths("rust-setup"), cache_paths("rust-cache-save"))

    def test_compiling_workflows_export_the_cache_build_settings(self):
        for name in COMPILING_WORKFLOWS:
            contents = text(f"workflows/{name}")
            for variable, value in CARGO_ENV.items():
                self.assertIn(f"  {variable}: '{value}'\n", contents, name)

    def test_gate_needs_exactly_the_gated_jobs(self):
        needs = re.search(r"  ci-gate:\n(?:.*\n)*?    needs: \[(.*)\]", text("workflows/ci.yml"))
        outputs = {"rust": "true", "service_any": "true", "packaging_any": "true"}
        expected = expectations({"changes": {"outputs": outputs}})
        self.assertEqual({n.strip() for n in needs[1].split(",")}, set(expected))

    def test_ci_jobs_run_on_their_cache_family_images(self):
        contents = text("workflows/ci.yml")
        for job, family in (("stable", "dev-linux"), ("msrv", "msrv-linux")):
            block = re.search(rf"\n  {job}:\n((?:    .*\n|\n)*)", contents)[1]
            self.assertIn(f"runs-on: {families()[family].runner}\n", block, job)
            self.assertIn(f"family: {family}\n", block, job)

    def test_third_party_actions_are_pinned_to_immutable_revisions(self):
        for path in GITHUB.rglob("*.yml"):
            for reference in re.findall(r"uses: (\S+)", path.read_text()):
                if reference.startswith(("./", "actions/")):
                    continue  # Local actions and GitHub's own actions.
                if reference.startswith("docker://"):
                    self.assertRegex(reference, r"@sha256:[0-9a-f]{64}$", path)
                else:
                    self.assertRegex(reference, r"@[0-9a-f]{40}$", path)

    def test_no_workflow_names_the_production_license_service(self):
        # Release trust comes only from packaging/license-embed.json.
        for path in GITHUB.rglob("*.yml"):
            self.assertNotIn(PRODUCTION_LICENSE_HOST, path.read_text(), path)

    def test_release_builds_never_embed_staging_trust(self):
        self.assertNotIn("license-staging", text("actions/release-build/action.yml"))

    def test_every_workflow_harness_is_classified_for_license_trials(self):
        referenced = set()
        for path in GITHUB.rglob("*.yml"):
            referenced |= set(
                re.findall(r"scripts/tests/([\w-]+\.(?:py|ps1|sh))\b", path.read_text())
            )
        referenced = {name for name in referenced if not name.startswith("test_")}
        known = set(PROVISIONING_HARNESSES) | NON_PROVISIONING_HARNESSES.keys()
        self.assertLessEqual(referenced, known, "classify new harnesses for license trials")

    def test_provisioning_harnesses_force_the_staging_license_service(self):
        sys.path.insert(0, str(HARNESSES))
        from staging_license import STAGING_URL

        for name in PROVISIONING_HARNESSES:
            contents = (HARNESSES / name).read_text(encoding="utf-8")
            if name.endswith(".py"):
                self.assertIn("from staging_license import staging_environment", contents, name)
                self.assertIn("staging_environment(os.environ)", contents, name)
                self.assertNotIn("dict(os.environ)", contents, name)
            else:
                self.assertIn("BEANKEEPER_LICENSE_ENVIRONMENT = 'staging'", contents, name)
                self.assertIn(f"BEANKEEPER_LICENSE_SERVICE_URL = '{STAGING_URL}'", contents, name)
                self.assertIn("packaging\\license-staging-keys.json", contents, name)

    def test_msrv_job_name_matches_the_workspace(self):
        major_minor = msrv_toolchain().rsplit(".", 1)[0]
        self.assertIn(f"name: MSRV / Rust {major_minor}\n", text("workflows/ci.yml"))


if __name__ == "__main__":
    unittest.main()
