"""Point every CI-launched Desktop binary at the staging license service.

Release builds embed production trust, and ``release.py license-env`` exports the
production URL into later workflow steps. Test harnesses that provision a
service therefore start a trial. This module forces the staging deployment into
the child environment so neither a new binary (``BEANKEEPER_LICENSE_ENVIRONMENT``)
nor an already published one (``BEANKEEPER_LICENSE_SERVICE_URL``) can reach
production.
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PRODUCTION_HOST = "license.beankeeper.govcraft.ai"
STAGING_URL = "https://license-staging.beankeeper.govcraft.ai"
# Staging public keys. Only unofficial builds honor a runtime keys file, so an
# official release keeps trusting production keys alone.
STAGING_KEYS = ROOT / "packaging" / "license-staging-keys.json"


def staging_environment(env):
    """Return a copy of ``env`` that can only reach the staging license service."""
    out = dict(env)
    out.update(
        BEANKEEPER_LICENSE_ENVIRONMENT="staging",
        BEANKEEPER_LICENSE_SERVICE_URL=STAGING_URL,
        BEANKEEPER_LICENSE_KEYS_FILE=str(STAGING_KEYS),
    )
    # Build-time only; dropping it keeps child processes from inheriting prod trust text.
    out.pop("BEANKEEPER_LICENSE_PUBLIC_KEYS_JSON", None)
    return out
