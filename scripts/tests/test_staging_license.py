"""The CI license harness can only ever reach the staging license service."""

import json
import unittest
from urllib.parse import urlsplit

from staging_license import PRODUCTION_HOST, ROOT, STAGING_KEYS, STAGING_URL, staging_environment

PRODUCTION_URL = f"https://{PRODUCTION_HOST}"


class StagingEnvironmentTests(unittest.TestCase):
    def test_overrides_the_production_url_exported_by_license_env(self):
        inherited = {
            "PATH": "/usr/bin",
            "BEANKEEPER_LICENSE_SERVICE_URL": PRODUCTION_URL,
            "BEANKEEPER_LICENSE_PUBLIC_KEYS_JSON": '{"prod-2026":"key"}',
            "BEANKEEPER_LICENSE_ENVIRONMENT": "production",
            "BEANKEEPER_LICENSE_KEYS_FILE": "/tmp/other.json",
        }
        env = staging_environment(inherited)
        self.assertEqual(env["BEANKEEPER_LICENSE_ENVIRONMENT"], "staging")
        self.assertEqual(env["BEANKEEPER_LICENSE_SERVICE_URL"], STAGING_URL)
        self.assertEqual(env["BEANKEEPER_LICENSE_KEYS_FILE"], str(STAGING_KEYS))
        self.assertNotIn("BEANKEEPER_LICENSE_PUBLIC_KEYS_JSON", env)
        self.assertEqual(env["PATH"], "/usr/bin")
        # The caller's mapping is left untouched.
        self.assertEqual(inherited["BEANKEEPER_LICENSE_SERVICE_URL"], PRODUCTION_URL)

    def test_staging_is_a_distinct_https_host(self):
        parts = urlsplit(STAGING_URL)
        self.assertEqual(parts.scheme, "https")
        self.assertNotEqual(parts.hostname, PRODUCTION_HOST)
        self.assertEqual(parts.path, "")

    def test_staging_keys_never_overlap_release_trust(self):
        staging = json.loads(STAGING_KEYS.read_text(encoding="utf-8"))
        release = json.loads((ROOT / "packaging/license-embed.json").read_text(encoding="utf-8"))
        self.assertEqual(release["service_url"], PRODUCTION_URL)
        self.assertTrue(staging)
        self.assertTrue(all(isinstance(value, str) and value for value in staging.values()))
        self.assertFalse(staging.keys() & release["public_keys"].keys())
        self.assertFalse(set(staging.values()) & set(release["public_keys"].values()))


if __name__ == "__main__":
    unittest.main()
