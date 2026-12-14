# PACOTE: Presets e bundles
# repo github/spec-kit @88a1d6c (MIT)

## Arquivos neste pacote
src/specify_cli/presets/__init__.py
src/specify_cli/presets/_catalog.py
src/specify_cli/presets/_catalog_versions.py
src/specify_cli/presets/_commands.py
src/specify_cli/presets/_manager.py
src/specify_cli/presets/_manager_commands.py
src/specify_cli/presets/_manager_skills.py
src/specify_cli/presets/_manifest.py
src/specify_cli/presets/_registry.py
src/specify_cli/presets/_resolver.py
src/specify_cli/presets/catalog/__init__.py
src/specify_cli/presets/catalog/command_add.py
src/specify_cli/presets/catalog/command_list.py
src/specify_cli/presets/catalog/command_remove.py
src/specify_cli/presets/command_add.py
src/specify_cli/presets/command_disable.py
src/specify_cli/presets/command_enable.py
src/specify_cli/presets/command_info.py
src/specify_cli/presets/command_list.py
src/specify_cli/presets/command_remove.py
src/specify_cli/presets/command_resolve.py
src/specify_cli/presets/command_search.py
src/specify_cli/presets/command_set_priority.py
src/specify_cli/presets/command_update.py
src/specify_cli/bundles/__init__.py
src/specify_cli/bundles/_commands.py
src/specify_cli/bundles/adapters.py
src/specify_cli/bundles/catalog/__init__.py
src/specify_cli/bundles/catalog/command_add.py
src/specify_cli/bundles/catalog/command_list.py
src/specify_cli/bundles/catalog/command_remove.py
src/specify_cli/bundles/catalog_config.py
src/specify_cli/bundles/catalog_stack.py
src/specify_cli/bundles/catalog_versions.py
src/specify_cli/bundles/catalogs.py
src/specify_cli/bundles/command_add.py
src/specify_cli/bundles/command_build.py
src/specify_cli/bundles/command_info.py
src/specify_cli/bundles/command_init.py
src/specify_cli/bundles/command_install.py
src/specify_cli/bundles/command_list.py
src/specify_cli/bundles/command_remove.py
src/specify_cli/bundles/command_search.py
src/specify_cli/bundles/command_update.py
src/specify_cli/bundles/command_validate.py
src/specify_cli/bundles/component_catalog.py
src/specify_cli/bundles/conflict.py
src/specify_cli/bundles/expansion.py
src/specify_cli/bundles/installer.py
src/specify_cli/bundles/manifest.py
src/specify_cli/bundles/packager.py
src/specify_cli/bundles/primitives.py
src/specify_cli/bundles/project.py
src/specify_cli/bundles/records.py
src/specify_cli/bundles/references.py
src/specify_cli/bundles/resolver.py
src/specify_cli/bundles/sources.py
src/specify_cli/bundles/validator.py
src/specify_cli/bundles/versioning.py
src/specify_cli/bundles/yamlio.py

## Cortados por tamanho: src/specify_cli/bundles/expansion.py, src/specify_cli/bundles/installer.py, src/specify_cli/bundles/packager.py, src/specify_cli/bundles/primitives.py, src/specify_cli/bundles/project.py, src/specify_cli/bundles/records.py, src/specify_cli/bundles/references.py, src/specify_cli/bundles/resolver.py, src/specify_cli/bundles/sources.py, src/specify_cli/bundles/validator.py, src/specify_cli/bundles/versioning.py, src/specify_cli/bundles/yamlio.py

===== ARQUIVO: src/specify_cli/presets/__init__.py =====
"""Preset domain exports; ``_commands.py`` registers the CLI handlers.

Handlers live in ``command_*.py`` and ``catalog/``. Domain implementations
live in private modules; package-level names preserve existing internal imports.
"""

from .._download_security import (
    MAX_JSON_CATALOG_BYTES as MAX_JSON_CATALOG_BYTES,
)
from .._download_security import (
    read_response_limited as read_response_limited,
)
from ..extensions import ExtensionRegistry as ExtensionRegistry
from ..shared_infra import verify_archive_sha256 as verify_archive_sha256
from ._catalog import PresetCatalog as PresetCatalog
from ._catalog import PresetCatalogEntry as PresetCatalogEntry
from ._manager import (
    _CONSTITUTION_PROVENANCE_FILE as _CONSTITUTION_PROVENANCE_FILE,
)
from ._manager import (
    _CONSTITUTION_SYNC_PRESET_ID as _CONSTITUTION_SYNC_PRESET_ID,
)
from ._manager import (
    PresetManager as PresetManager,
)
from ._manager import (
    _constitution_is_generated as _constitution_is_generated,
)
from ._manager import (
    _constitution_provenance_matches_preset as _constitution_provenance_matches_preset,
)
from ._manager import (
    _content_sha256 as _content_sha256,
)
from ._manager import (
    _is_comparable_version as _is_comparable_version,
)
from ._manager import (
    _materialize_constitution_template as _materialize_constitution_template,
)
from ._manager_commands import _substitute_core_template as _substitute_core_template
from ._manifest import (
    VALID_PRESET_STRATEGIES as VALID_PRESET_STRATEGIES,
)
from ._manifest import (
    VALID_PRESET_TEMPLATE_TYPES as VALID_PRESET_TEMPLATE_TYPES,
)
from ._manifest import (
    VALID_SCRIPT_STRATEGIES as VALID_SCRIPT_STRATEGIES,
)
from ._manifest import (
    PresetCompatibilityError as PresetCompatibilityError,
)
from ._manifest import (
    PresetError as PresetError,
)
from ._manifest import (
    PresetManifest as PresetManifest,
)
from ._manifest import (
    PresetValidationError as PresetValidationError,
)
from ._registry import PresetRegistry as PresetRegistry
from ._resolver import PresetResolver as PresetResolver


===== ARQUIVO: src/specify_cli/presets/_catalog.py =====
"""Preset catalog retrieval and downloads (private domain implementation)."""

import hashlib
import json
import os
import tempfile
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Dict, List, Optional

import yaml

from .._download_security import (
    archive_format_from_name,
    archive_suffix,
    build_safe_download_path,
    detect_archive_format,
    is_https_or_localhost_http,
    is_safe_download_redirect,
)
from ._catalog_versions import available_versions, select_release
from ._manifest import PresetError, PresetValidationError


class PresetCatalogValidationError(PresetError):
    """A catalog supplied invalid content rather than being unreachable."""


def _decode_catalog_json(raw: str | bytes, url: str) -> Any:
    """Reject duplicate keys before JSON parsing discards conflicting records."""

    def unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
        result: dict[str, Any] = {}
        for key, value in pairs:
            if key in result:
                raise PresetCatalogValidationError(
                    f"Invalid preset catalog format from {url}: duplicate JSON key '{key}'."
                )
            result[key] = value
        return result

    try:
        return json.loads(raw, object_pairs_hook=unique_object)
    except json.JSONDecodeError as exc:
        raise PresetCatalogValidationError(
            f"Invalid preset catalog format from {url}: invalid JSON ({exc})"
        ) from exc
    except UnicodeError as exc:
        raise PresetCatalogValidationError(
            f"Invalid preset catalog format from {url}: invalid encoding ({exc})"
        ) from exc
    except RecursionError as exc:
        raise PresetCatalogValidationError(
            f"Invalid preset catalog format from {url}: excessive nesting ({exc})"
        ) from exc
    except ValueError as exc:
        raise PresetCatalogValidationError(
            f"Invalid preset catalog format from {url}: invalid JSON value ({exc})"
        ) from exc


def _select_catalog_release(
    pack_id: str, pack: dict[str, Any], version: str | None
) -> dict[str, Any] | None:
    if "releases" in pack and pack.get("id", pack_id) != pack_id:
        raise PresetCatalogValidationError(
            f"Preset '{pack_id}' has an inconsistent catalog ID."
        )
    try:
        return select_release({**pack, "id": pack_id}, version)
    except PresetError as exc:
        raise PresetCatalogValidationError(str(exc)) from exc


@dataclass
class PresetCatalogEntry:
    """Represents a single entry in the preset catalog stack."""
    url: str
    name: str
    priority: int
    install_allowed: bool
    description: str = ""


class PresetCatalog:
    """Manages preset catalog fetching, caching, and searching.

    Supports multi-catalog stacks with priority-based resolution,
    mirroring the extension catalog system.
    """

    DEFAULT_CATALOG_URL = "https://raw.githubusercontent.com/github/spec-kit/main/presets/catalog.json"
    COMMUNITY_CATALOG_URL = "https://raw.githubusercontent.com/github/spec-kit/main/presets/catalog.community.json"
    CACHE_DURATION = 3600  # 1 hour in seconds

    def __init__(self, project_root: Path):
        """Initialize preset catalog manager.

        Args:
            project_root: Root directory of the spec-kit project
        """
        self.project_root = project_root
        self.presets_dir = project_root / ".specify" / "presets"
        self.cache_dir = self.presets_dir / ".cache"
        self.cache_file = self.cache_dir / "catalog.json"
        self.cache_metadata_file = self.cache_dir / "catalog-metadata.json"

    def _validate_catalog_url(self, url: str) -> None:
        """Validate that a catalog URL uses HTTPS, including local hosts.

        Args:
            url: URL to validate

        Raises:
            PresetValidationError: If URL is invalid or uses non-HTTPS scheme
        """
        from urllib.parse import urlparse

        try:
            parsed = urlparse(url)
            hostname = parsed.hostname
            # Accessing ``port`` performs urllib's syntax/range validation;
            # ``hostname`` alone does not, so a non-numeric or out-of-range
            # port would otherwise pass validation here and only fail later,
            # at fetch time, as a raw error this function does not translate
            # into PresetValidationError. Mirrors specify_cli.catalogs and
            # bundler/services/adapters.py's copy of this same guard.
            _ = parsed.port
        except ValueError:
            raise PresetValidationError(f"Catalog URL is malformed: {url}") from None
        if parsed.scheme != "https":
            # A scheme-less value (``example.com/catalog.json``) would otherwise read
            # "got ://". The value itself is not echoed: callers render errors as Rich markup.
            got = f"{parsed.scheme}://" if parsed.scheme else "a URL with no scheme"
            raise PresetValidationError(
                f"Catalog URL must use HTTPS (got {got})."
            )
        # Check hostname, not netloc: netloc is truthy for host-less URLs like
        # "https://:8080" or "https://user@", so the host guarantee this error
        # promises would not actually hold. hostname is None in those cases (#3209).
        if not hostname:
            raise PresetValidationError(
                "Catalog URL must be a valid URL with a host."
            )

    def _make_request(self, url: str):
        """Build a urllib Request, adding auth headers when a provider matches.

        Delegates to :func:`specify_cli.authentication.http.build_request`.
        """
        from specify_cli.authentication.http import build_request
        return build_request(url)

    def _open_url(
        self,
        url: str,
        timeout: int = 10,
        extra_headers: Optional[Dict[str, str]] = None,
        redirect_validator=None,
    ):
        """Open a URL with provider-based auth, trying each configured provider.

        Delegates to :func:`specify_cli.authentication.http.open_url`.
        *redirect_validator*, when provided, is invoked as ``(old_url, new_url)``
        before EACH redirect hop, so an HTTPS host guarantee can be enforced on
        every intermediate URL, not just the terminal one.
        """
        from specify_cli.authentication.http import open_url
        return open_url(
            url,
            timeout,
            extra_headers=extra_headers,
            redirect_validator=redirect_validator,
        )

    def _resolve_github_release_asset_api_url(
        self,
        download_url: str,
        timeout: int = 60,
    ) -> Optional[str]:
        """Resolve a GitHub release asset URL to its REST API asset URL.

        Passes the ``github`` provider hosts from ``auth.json`` so GitHub
        Enterprise Server release assets resolve via ``/api/v3``.
        """
        from specify_cli.authentication.github_http import (
            resolve_github_release_asset_api_url,
        )
        from specify_cli.authentication.http import github_provider_hosts

        return resolve_github_release_asset_api_url(
            download_url,
            self._open_url,
            timeout=timeout,
            github_hosts=github_provider_hosts(),
        )

    def _validate_catalog_payload(self, catalog_data: Any, url: str) -> None:
        """Validate a parsed preset-catalog payload's shape.

        Applied to both network-fetched and cache-loaded payloads so a
        once-poisoned cache (older spec-kit version, manual edit, upstream
        served a bad payload before the network-side guards were added)
        cannot re-crash ``_get_merged_packs`` on subsequent calls.

        Checking only key presence would let a payload like
        ``{"presets": []}`` or ``{"presets": null}`` slip through here and
        then crash with ``AttributeError: 'list' object has no attribute
        'items'`` deep inside ``_get_merged_packs``. The sibling
        integration catalog reader already guards both the root object and
        the nested mapping (see ``integrations/catalog.py``); the preset
        catalog must stay consistent so a malformed payload surfaces as
        the user-facing ``Invalid preset catalog format`` error instead of
        a raw Python traceback.

        Args:
            catalog_data: Parsed JSON payload from the catalog source.
            url: Source URL — used in the error message so the user can
                tell which catalog in a multi-catalog stack is malformed.

        Raises:
            PresetError: If the payload's shape is invalid.
        """
        if not isinstance(catalog_data, dict):
            raise PresetCatalogValidationError(
                f"Invalid preset catalog format from {url}: "
                "expected a JSON object"
            )
        if (
            "schema_version" not in catalog_data
            or "presets" not in catalog_data
        ):
            raise PresetCatalogValidationError(f"Invalid preset catalog format from {url}")
        if not isinstance(catalog_data.get("presets"), dict):
            raise PresetCatalogValidationError(
                f"Invalid preset catalog format from {url}: "
                "'presets' must be a JSON object"
            )

    def _load_catalog_config(self, config_path: Path) -> Optional[List[PresetCatalogEntry]]:
        """Load catalog stack configuration from a YAML file.

        Args:
            config_path: Path to preset-catalogs.yml

        Returns:
            Ordered list of PresetCatalogEntry objects, or None if file
            doesn't exist or contains no valid catalog entries.

        Raises:
            PresetValidationError: If any catalog entry has an invalid URL,
                the file cannot be parsed, or a priority value is invalid.
        """
        if not config_path.exists():
            return None
        try:
            data = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        except (yaml.YAMLError, OSError, UnicodeError) as e:
            raise PresetValidationError(
                f"Failed to read catalog config {config_path}: {e}"
            )
        # Do NOT coerce with ``or {}`` here: that also turns a FALSY
        # non-mapping top level (``[]``, ``false``, ``0``, ``''``) into ``{}``
        # and silently swallows it, while a TRUTHY non-mapping (``5``, a bare
        # list) correctly raises below. Only an empty document/explicit
        # ``null`` means "no document".
        if data is None:
            return None
        if not isinstance(data, dict):
            raise PresetValidationError(
                f"Invalid catalog config {config_path}: expected a mapping at root, got {type(data).__name__}"
            )
        # Same asymmetry one nesting level down: the shape check has to run
        # BEFORE the emptiness check, or a FALSY non-list ``catalogs`` value
        # (``{}``, ``''``, ``0``, ``false``) is silently swallowed as "no
        # catalogs" while a TRUTHY non-list (``catalogs: "not-a-list"``)
        # correctly raises. An absent key or an explicit ``catalogs: null``
        # both keep their existing "nothing configured here" behavior.
        catalogs_data = data.get("catalogs")
        if catalogs_data is None:
            return None
        if not isinstance(catalogs_data, list):
            raise PresetValidationError(
                f"Invalid catalog config: 'catalogs' must be a list, got {type(catalogs_data).__name__}"
            )
        if not catalogs_data:
            return None
        entries: List[PresetCatalogEntry] = []
        for idx, item in enumerate(catalogs_data):
            if not isinstance(item, dict):
                raise PresetValidationError(
                    f"Invalid catalog entry at index {idx}: expected a mapping, got {type(item).__name__}"
                )
            url = str(item.get("url", "")).strip()
            if not url:
                continue
            self._validate_catalog_url(url)
            raw_priority = item.get("priority", idx + 1)
            # Reject bools explicitly: ``bool`` is a subclass of ``int`` so
            # ``int(True)`` silently returns 1, which would let a YAML
            # ``priority: true`` slip through as a valid priority of 1. The
            # sibling integration-catalog reader in ``catalogs.py`` already
            # guards this; mirror the check here so the three catalog
            # validators stay consistent.
            if isinstance(raw_priority, bool):
                raise PresetValidationError(
                    f"Invalid priority for catalog '{item.get('name', idx + 1)}': "
                    f"expected integer, got {raw_priority!r}"
                )
            try:
                priority = int(raw_priority)
            except (TypeError, ValueError, OverflowError):
                # OverflowError: int(float("inf")) — a YAML ``priority: .inf``
                # would otherwise escape as an uncaught traceback instead of the
                # clean validation error (mirrors catalogs.py).
                raise PresetValidationError(
                    f"Invalid priority for catalog '{item.get('name', idx + 1)}': "
                    f"expected integer, got {raw_priority!r}"
                )
            raw_install = item.get("install_allowed", False)
            if isinstance(raw_install, str):
                install_allowed = raw_install.strip().lower() in ("true", "yes", "1")
            else:
                install_allowed = bool(raw_install)
            raw_name = item.get("name")
            name = str(raw_name).strip() if raw_name is not None else ""
            if not name:
                name = f"catalog-{len(entries) + 1}"

            entries.append(PresetCatalogEntry(
                url=url,
                name=name,
                priority=priority,
                install_allowed=install_allowed,
                description=str(item.get("description", "")),
            ))
        entries.sort(key=lambda e: e.priority)
        return entries if entries else None

    def get_active_catalogs(self) -> List[PresetCatalogEntry]:
        """Get the ordered list of active preset catalogs.

        Resolution order:
        1. SPECKIT_PRESET_CATALOG_URL env var — single catalog replacing all defaults
        2. Project-level .specify/preset-catalogs.yml
        3. User-level ~/.specify/preset-catalogs.yml
        4. Built-in default stack (default + community)

        Returns:
            List of PresetCatalogEntry objects sorted by priority (ascending)

        Raises:
            PresetValidationError: If a catalog URL is invalid
        """
        import sys

        # 1. SPECKIT_PRESET_CATALOG_URL env var replaces all defaults
        if env_value := os.environ.get("SPECKIT_PRESET_CATALOG_URL"):
            catalog_url = env_value.strip()
            self._validate_catalog_url(catalog_url)
            if catalog_url != self.DEFAULT_CATALOG_URL:
                if not getattr(self, "_non_default_catalog_warning_shown", False):
                    print(
                        "Warning: Using non-default preset catalog. "
                        "Only use catalogs from sources you trust.",
                        file=sys.stderr,
                    )
                    self._non_default_catalog_warning_shown = True
            return [PresetCatalogEntry(url=catalog_url, name="custom", priority=1, install_allowed=True, description="Custom catalog via SPECKIT_PRESET_CATALOG_URL")]

        # 2. Project-level config overrides all defaults
        project_config_path = self.project_root / ".specify" / "preset-catalogs.yml"
        catalogs = self._load_catalog_config(project_config_path)
        if catalogs is not None:
            return catalogs

        # 3. User-level config
        user_config_path = Path.home() / ".specify" / "preset-catalogs.yml"
        catalogs = self._load_catalog_config(user_config_path)
        if catalogs is not None:
            return catalogs

        # 4. Built-in default stack
        return [
            PresetCatalogEntry(url=self.DEFAULT_CATALOG_URL, name="default", priority=1, install_allowed=True, description="Built-in catalog of installable presets"),
            PresetCatalogEntry(url=self.COMMUNITY_CATALOG_URL, name="community", priority=2, install_allowed=False, description="Community-contributed presets (discovery only)"),
        ]

    def get_catalog_url(self) -> str:
        """Get the primary catalog URL.

        Returns the URL of the highest-priority catalog. Kept for backward
        compatibility. Use get_active_catalogs() for full multi-catalog support.

        Returns:
            URL of the primary catalog
        """
        active = self.get_active_catalogs()
        return active[0].url if active else self.DEFAULT_CATALOG_URL

    def _get_cache_paths(self, url: str):
        """Get cache file paths for a given catalog URL.

        For the DEFAULT_CATALOG_URL, uses legacy cache files for backward
        compatibility. For all other URLs, uses URL-hash-based cache files.

        Returns:
            Tuple of (cache_file_path, cache_metadata_path)
        """
        if url == self.DEFAULT_CATALOG_URL:
            return self.cache_file, self.cache_metadata_file
        url_hash = hashlib.sha256(url.encode()).hexdigest()[:16]
        return (
            self.cache_dir / f"catalog-{url_hash}.json",
            self.cache_dir / f"catalog-{url_hash}-metadata.json",
        )

    def _is_url_cache_valid(self, url: str) -> bool:
        """Check if cached catalog for a specific URL is still valid."""
        cache_file, metadata_file = self._get_cache_paths(url)
        if not cache_file.exists() or not metadata_file.exists():
            return False
        try:
            metadata = json.loads(metadata_file.read_text(encoding="utf-8"))
            cached_at = datetime.fromisoformat(metadata.get("cached_at", ""))
            if cached_at.tzinfo is None:
                cached_at = cached_at.replace(tzinfo=timezone.utc)
            age_seconds = (
                datetime.now(timezone.utc) - cached_at
            ).total_seconds()
            return age_seconds < self.CACHE_DURATION
        except (
            json.JSONDecodeError,
            OSError,
            UnicodeError,
            ValueError,
            KeyError,
            TypeError,
            AttributeError,
        ):
            # Cache validity is best-effort: invalid/missing fields, an
            # unreadable metadata file (permissions / disk), a wrongly
            # encoded one (written by a tool using the system locale
            # codec), or a metadata payload that parses to a non-mapping
            # like ``[]`` or ``"oops"`` (so ``metadata.get(...)`` raises
            # ``AttributeError``) all degrade to "cache invalid" so the
            # caller falls through to a network refetch instead of
            # crashing.
            return False

    def _fetch_single_catalog(self, entry: PresetCatalogEntry, force_refresh: bool = False) -> Dict[str, Any]:
        """Fetch a single catalog with per-URL caching.

        Args:
            entry: PresetCatalogEntry describing the catalog to fetch
            force_refresh: If True, bypass cache

        Returns:
            Catalog data dictionary

        Raises:
            PresetError: If catalog cannot be fetched
        """
        # Honor the established package-level patch points during extraction.
        from . import MAX_JSON_CATALOG_BYTES, read_response_limited

        cache_file, metadata_file = self._get_cache_paths(entry.url)

        # Use cache if valid. A previously-cached payload must clear the
        # same shape checks as a freshly-fetched one — otherwise a once-
        # poisoned cache would re-crash on every invocation despite the
        # cache being "valid" by age. If validation fails on the cached
        # read, fall through to the network fetch path so the cache gets
        # refreshed.
        if not force_refresh and self._is_url_cache_valid(entry.url):
            try:
                cached_data = _decode_catalog_json(
                    cache_file.read_text(encoding="utf-8"), entry.url
                )
                self._validate_catalog_payload(cached_data, entry.url)
                return cached_data
            except (json.JSONDecodeError, OSError, UnicodeError, PresetError):
                # Cache is best-effort: a JSON-decode failure, an OS-level
                # read failure (permissions / disk / handle limit), or a
                # text-encoding failure on a cache file written by an
                # older client all fall through to the network fetch path.
                # Only the network failure is surfaced to the caller.
                pass

        try:
            # Validate EVERY redirect hop (not just the terminal URL): an
            # https -> http -> attacker-controlled-https chain would pass a
            # final-URL-only check while the insecure intermediate hop lets a
            # network attacker rewrite the next redirect. redirect_validator runs
            # before each hop; the final geturl() check is retained as a
            # belt-and-braces guard. Mirrors bundler/services/adapters.py.
            def _validate_redirect(_old_url: str, new_url: str) -> None:
                self._validate_catalog_url(new_url)

            with self._open_url(
                entry.url, timeout=10, redirect_validator=_validate_redirect
            ) as response:
                final_url = response.geturl()
                if final_url != entry.url:
                    self._validate_catalog_url(final_url)
                catalog_data = _decode_catalog_json(
                    read_response_limited(
                        response,
                        max_bytes=MAX_JSON_CATALOG_BYTES,
                        error_type=PresetCatalogValidationError,
                        label=f"preset catalog {entry.url}",
                    ),
                    entry.url,
                )

            self._validate_catalog_payload(catalog_data, entry.url)

            # Both files are written explicitly as UTF-8 to match the
            # ``read_text(encoding="utf-8")`` on the read side and the
            # ``integrations/catalog.py`` precedent. Without this,
            # platforms whose default encoding isn't UTF-8 would write
            # locale-encoded bytes the read path can't decode, forcing an
            # unnecessary refetch on every invocation. The write itself
            # is best-effort like the read side: an unwritable cache dir
            # (read-only checkout, permissions) must not be re-raised as
            # a ``PresetError`` for a payload that was already fetched
            # and validated.
            try:
                self.cache_dir.mkdir(parents=True, exist_ok=True)
                cache_file.write_text(
                    json.dumps(catalog_data, indent=2), encoding="utf-8"
                )
                metadata = {
                    "cached_at": datetime.now(timezone.utc).isoformat(),
                    "catalog_url": entry.url,
                }
                metadata_file.write_text(
                    json.dumps(metadata, indent=2), encoding="utf-8"
                )
            except OSError:
                pass  # Cache is best-effort; proceed with fetched data

            return catalog_data

        except (ImportError, Exception) as e:
            if isinstance(e, PresetError):
                raise
            raise PresetError(
                f"Failed to fetch preset catalog from {entry.url}: {e}"
            )

    def _get_merged_packs(
        self,
        force_refresh: bool = False,
        *,
        pack_id: str | None = None,
        active_catalogs: List[PresetCatalogEntry] | None = None,
    ) -> Dict[str, Dict[str, Any]]:
        """Fetch and merge presets from all active catalogs.

        Higher-priority catalogs (lower priority number) win on ID conflicts.
        For a requested ID, stop at the first matching catalog so malformed
        lower-priority sources cannot block its winning entry.

        Returns:
            Merged dictionary of pack_id -> pack_data
        """
        if active_catalogs is None:
            active_catalogs = self.get_active_catalogs()
        merged: Dict[str, Dict[str, Any]] = {}
        first_fetch_error: PresetError | None = None
        readable_source = False

        sources = active_catalogs if pack_id is not None else reversed(active_catalogs)
        for entry in sources:
            try:
                data = self._fetch_single_catalog(entry, force_refresh)
                readable_source = True
                for found_id, pack_data in data.get("presets", {}).items():
                    if pack_id is not None and found_id != pack_id:
                        continue
                    # Untargeted searches skip malformed entries; an exact
                    # matching ID must fail instead of falling through to a
                    # lower-priority installable source.
                    if not isinstance(pack_data, dict):
                        if pack_id is not None:
                            raise PresetCatalogValidationError(
                                f"Invalid preset catalog entry for '{pack_id}' "
                                f"from {entry.url}: expected a JSON object"
                            )
                        continue
                    pack_data_with_catalog = {**pack_data, "_catalog_name": entry.name, "_install_allowed": entry.install_allowed}
                    merged[found_id] = pack_data_with_catalog
                    if pack_id is not None:
                        return merged
            except PresetCatalogValidationError:
                raise
            except PresetError as exc:
                if first_fetch_error is None:
                    first_fetch_error = exc
                continue

        if not readable_source and first_fetch_error is not None:
            raise first_fetch_error
        return merged

    def is_cache_valid(self) -> bool:
        """Check if cached catalog is still valid.

        Returns ``False`` for any read/decoding failure on the metadata
        file (missing fields, malformed JSON, permissions / disk errors,
        wrong text encoding) so callers fall through to a network refetch
        instead of crashing. Treating cache validity as best-effort
        matches the contract used by ``_is_url_cache_valid`` above.

        Returns:
            True if cache exists and is within cache duration
        """
        if not self.cache_file.exists() or not self.cache_metadata_file.exists():
            return False

        try:
            metadata = json.loads(
                self.cache_metadata_file.read_text(encoding="utf-8")
            )
            cached_at = datetime.fromisoformat(metadata.get("cached_at", ""))
            if cached_at.tzinfo is None:
                cached_at = cached_at.replace(tzinfo=timezone.utc)
            age_seconds = (
                datetime.now(timezone.utc) - cached_at
            ).total_seconds()
            return age_seconds < self.CACHE_DURATION
        except (
            json.JSONDecodeError,
            OSError,
            UnicodeError,
            ValueError,
            KeyError,
            TypeError,
            AttributeError,
        ):
            # ``AttributeError`` covers the case where the metadata file
            # parses to a non-mapping (``[]``, ``"oops"``, ``42``) so
            # ``metadata.get(...)`` would otherwise crash. All decode /
            # shape failures degrade to "cache invalid" so the caller
            # falls through to a network refetch.
            return False

    def fetch_catalog(self, force_refresh: bool = False) -> Dict[str, Any]:
        """Fetch preset catalog from URL or cache.

        Args:
            force_refresh: If True, bypass cache and fetch from network

        Returns:
            Catalog data dictionary

        Raises:
            PresetError: If catalog cannot be fetched
        """
        from . import MAX_JSON_CATALOG_BYTES, read_response_limited

        catalog_url = self.get_catalog_url()

        # Match the ``_fetch_single_catalog`` cache contract: a poisoned
        # or unreadable cache silently falls through to a network refetch
        # rather than crashing the caller. ``_validate_catalog_payload``
        # is reused here so a cache written by an older client
        # (pre-validation) is rejected and refreshed instead of returning
        # the stale malformed payload.
        if not force_refresh and self.is_cache_valid():
            try:
                metadata = json.loads(
                    self.cache_metadata_file.read_text(encoding="utf-8")
                )
                if metadata.get("catalog_url") == catalog_url:
                    cached_data = _decode_catalog_json(
                        self.cache_file.read_text(encoding="utf-8"), catalog_url
                    )
                    self._validate_catalog_payload(cached_data, catalog_url)
                    return cached_data
            except (json.JSONDecodeError, OSError, UnicodeError, PresetError):
                # Cache is corrupt, unreadable, or fails the shape check;
                # fall through to network fetch.
                pass

        try:
            # Same redirect hardening as _fetch_single_catalog: validate every
            # redirect hop AND the final URL so this legacy single-catalog path
            # is not vulnerable to an HTTPS->HTTP redirected payload either.
            def _validate_redirect(_old_url: str, new_url: str) -> None:
                self._validate_catalog_url(new_url)

            with self._open_url(
                catalog_url, timeout=10, redirect_validator=_validate_redirect
            ) as response:
                final_url = response.geturl()
                if final_url != catalog_url:
                    self._validate_catalog_url(final_url)
                catalog_data = _decode_catalog_json(
                    read_response_limited(
                        response,
                        max_bytes=MAX_JSON_CATALOG_BYTES,
                        error_type=PresetCatalogValidationError,
                        label=f"preset catalog {catalog_url}",
                    ),
                    catalog_url,
                )

            # Validate catalog structure. Reuses the same helper as
            # ``_fetch_single_catalog`` so all three branches (root type,
            # missing keys, nested-mapping type) stay consistent.
            self._validate_catalog_payload(catalog_data, catalog_url)

            # Save to cache. Explicit UTF-8 on both writes mirrors the
            # ``read_text(encoding="utf-8")`` on the read side and the
            # ``integrations/catalog.py`` precedent — otherwise platforms
            # whose default encoding isn't UTF-8 would write
            # locale-encoded bytes the read path can't decode, forcing an
            # unnecessary refetch on every invocation. Like the read
            # side, the write is best-effort: an unwritable cache dir
            # must not be re-raised as a ``PresetError`` for a payload
            # that was already fetched and validated.
            try:
                self.cache_dir.mkdir(parents=True, exist_ok=True)
                self.cache_file.write_text(
                    json.dumps(catalog_data, indent=2), encoding="utf-8"
                )

                metadata = {
                    "cached_at": datetime.now(timezone.utc).isoformat(),
                    "catalog_url": catalog_url,
                }
                self.cache_metadata_file.write_text(
                    json.dumps(metadata, indent=2), encoding="utf-8"
                )
            except OSError:
                pass  # Cache is best-effort; proceed with fetched data

            return catalog_data

        except (ImportError, Exception) as e:
            if isinstance(e, PresetError):
                raise
            raise PresetError(
                f"Failed to fetch preset catalog from {catalog_url}: {e}"
            )

    def search(
        self,
        query: Optional[str] = None,
        tag: Optional[str] = None,
        author: Optional[str] = None,
    ) -> List[Dict[str, Any]]:
        """Search catalog for presets.

        Searches across all active catalogs (merged by priority) so that
        community and custom catalogs are included in results.

        Args:
            query: Search query (searches name, description, tags)
            tag: Filter by specific tag
            author: Filter by author name

        Returns:
            List of matching preset metadata
        """
        active_catalogs = self.get_active_catalogs()
        try:
            packs = self._get_merged_packs(active_catalogs=active_catalogs)
        except PresetCatalogValidationError:
            raise
        except PresetError:
            return []

        results = []

        for pack_id, pack_data in packs.items():
            _select_catalog_release(pack_id, pack_data, None)
            if author:
                author_val = pack_data.get("author", "")
                if not isinstance(author_val, str):
                    author_val = str(author_val) if author_val is not None else ""
                if author_val.lower() != author.lower():
                    continue

            if tag:
                raw_tags = pack_data.get("tags", [])
                tags_list = raw_tags if isinstance(raw_tags, list) else []
                if tag.lower() not in [
                    str(t).lower() for t in tags_list
                ]:
                    continue

            if query:
                query_lower = query.lower()
                raw_tags = pack_data.get("tags", [])
                tags_list = raw_tags if isinstance(raw_tags, list) else []
                name_val = pack_data.get("name", "")
                desc_val = pack_data.get("description", "")
                searchable_text = " ".join(
                    [
                        str(name_val) if name_val is not None else "",
                        str(desc_val) if desc_val is not None else "",
                        pack_id,
                    ]
                    + [str(t) for t in tags_list]
                ).lower()

                if query_lower not in searchable_text:
                    continue

            results.append({**pack_data, "id": pack_id})

        return results

    def get_pack_info(
        self, pack_id: str, version: str | None = None
    ) -> dict[str, Any] | None:
        """Get detailed information about a specific preset.

        Searches active catalogs in priority order, stopping at the winning ID.

        Args:
            pack_id: ID of the preset

        Returns:
            Pack metadata or None if not found
        """
        packs = self._get_merged_packs(pack_id=pack_id)

        if pack_id in packs:
            return _select_catalog_release(pack_id, packs[pack_id], version)
        return None

    def get_pack_versions(self, pack_id: str) -> list[str]:
        """List the versions advertised by the winning catalog entry."""
        pack = self.get_pack_info(pack_id)
        return available_versions(pack) if pack is not None else []

    def download_pack(
        self, pack_id: str, target_dir: Optional[Path] = None
    ) -> Path:
        """Download the advertised current preset archive from a catalog."""
        pack_info = self.get_pack_info(pack_id)
        if pack_info is None:
            raise PresetError(f"Preset '{pack_id}' not found in catalog")
        return self.download_pack_info(pack_info, target_dir)

    def download_pack_info(
        self, pack_info: dict[str, Any], target_dir: Path | None = None
    ) -> Path:
        """Download an already-selected release without resolving its ID again.

        Args:
            pack_info: Metadata returned by get_pack_info
            target_dir: Directory to save the archive

        Returns:
            Path to the downloaded archive

        Raises:
            PresetError: If pack not found or download fails
        """
        import urllib.error

        from . import read_response_limited, verify_archive_sha256

        pack_id = pack_info["id"]

        # Bundled presets without a download URL must be installed locally
        if pack_info.get("bundled") and not pack_info.get("download_url"):
            from ..extensions import REINSTALL_COMMAND
            raise PresetError(
                f"Preset '{pack_id}' is bundled with spec-kit and has no download URL. "
                f"It should be installed from the local package. "
                f"Use 'specify preset add {pack_id}' to install from the bundled package, "
                f"or reinstall spec-kit if the bundled files are missing: {REINSTALL_COMMAND}"
            )

        if not pack_info.get("_install_allowed", True):
            catalog_name = pack_info.get("_catalog_name", "unknown")
            raise PresetError(
                f"Preset '{pack_id}' is from the '{catalog_name}' catalog which does not allow installation. "
                f"Use --from with the preset's repository URL instead."
            )

        download_url = pack_info.get("download_url")
        if not download_url:
            raise PresetError(
                f"Preset '{pack_id}' has no download URL"
            )
        if not isinstance(download_url, str):
            raise PresetError(
                f"Preset download URL is malformed: {download_url}"
            )

        from urllib.parse import urlparse

        # A malformed authority (e.g. an unterminated IPv6 bracket
        # "https://[::1") makes urlparse / hostname access raise ValueError.
        # The download_url comes from catalog payload data, so surface a clean
        # PresetError rather than leaking a raw ValueError past the command
        # handler (which only catches PresetError). Mirrors catalogs (#3435)
        # and workflows/catalog.py (#3484).
        try:
            parsed = urlparse(download_url)
            hostname = parsed.hostname
            parsed.port
        except ValueError:
            raise PresetError(
                f"Preset download URL is malformed: {download_url}"
            ) from None
        if not hostname:
            raise PresetError(
                f"Preset download URL is malformed: {download_url}"
            )
        if not is_https_or_localhost_http(download_url):
            raise PresetError(
                f"Preset download URL must use HTTPS: {download_url}"
            )

        if target_dir is None:
            target_dir = self.cache_dir / "downloads"
        target_dir = Path(target_dir)
        version = pack_info.get("version", "unknown")
        declared_format = archive_format_from_name(download_url)
        build_safe_download_path(
            target_dir,
            pack_id,
            version,
            error_type=PresetError,
            label="preset",
            suffix=archive_suffix(declared_format or "tar.gz"),
        )
        target_dir.mkdir(parents=True, exist_ok=True)

        original_download_url = download_url
        extra_headers = None
        resolved_download_url = self._resolve_github_release_asset_api_url(download_url)
        if resolved_download_url:
            download_url = resolved_download_url
            extra_headers = {"Accept": "application/octet-stream"}

        staging_path: Path | None = None
        try:
            def _validate_redirect(old_url: str, new_url: str) -> None:
                if not is_safe_download_redirect(old_url, new_url):
                    raise PresetError(
                        f"Preset download redirected to a disallowed URL: {new_url}"
                    )

            with self._open_url(
                download_url,
                timeout=60,
                extra_headers=extra_headers,
                redirect_validator=_validate_redirect,
            ) as response:
                archive_data = read_response_limited(
                    response,
                    error_type=PresetError,
                    label=f"preset '{pack_id}' download",
                )
                response_url = (
                    response.geturl()
                    if hasattr(response, "geturl")
                    else download_url
                )
                final_url = response_url if isinstance(response_url, str) else download_url
                if not is_https_or_localhost_http(final_url) or (
                    final_url != download_url
                    and not is_safe_download_redirect(download_url, final_url)
                ):
                    raise PresetError(
                        f"Preset download redirected to a disallowed URL: {final_url}"
                    )
                content_type = (
                    response.getheader("Content-Type")
                    if hasattr(response, "getheader")
                    else None
                )

            verify_archive_sha256(
                archive_data, pack_info.get("sha256"), pack_id, PresetError
            )

            with tempfile.NamedTemporaryFile(
                prefix="preset-download-",
                suffix=".archive",
                dir=target_dir,
                delete=False,
            ) as staging_file:
                staging_path = Path(staging_file.name)
                staging_file.write(archive_data)
            archive_format = detect_archive_format(
                staging_path,
                source_name=(
                    final_url
                    if archive_format_from_name(final_url) is not None
                    else original_download_url
                ),
                content_type=content_type,
                error_type=PresetError,
            )
            archive_path = build_safe_download_path(
                target_dir,
                pack_id,
                version,
                error_type=PresetError,
                label="preset",
                suffix=archive_suffix(archive_format),
            )
            os.replace(staging_path, archive_path)
            staging_path = None
            return archive_path

        except urllib.error.URLError as e:
            raise PresetError(
                f"Failed to download preset from {download_url}: {e}"
            )
        except IOError as e:
            raise PresetError(f"Failed to save preset archive: {e}")
        finally:
            if staging_path is not None:
                staging_path.unlink(missing_ok=True)

    def clear_cache(self):
        """Clear all catalog cache files, including per-URL hashed caches."""
        if self.cache_dir.exists():
            for f in self.cache_dir.iterdir():
                if f.is_file() and f.name.startswith("catalog"):
                    f.unlink(missing_ok=True)


===== ARQUIVO: src/specify_cli/presets/_catalog_versions.py =====
"""Validate and select releases from a preset catalog entry."""

from __future__ import annotations

import re
from typing import Any

from packaging.specifiers import InvalidSpecifier, SpecifierSet
from packaging.version import InvalidVersion, Version

from .._download_security import is_https_or_localhost_http
from ._manifest import PresetError, PresetManifest, PresetValidationError

_SHA256 = re.compile(r"^[0-9a-fA-F]{64}$")
_CURRENT_FIELDS = frozenset(
    {"version", "download_url", "sha256", "requires", "provides", "bundled", "releases"}
)


def _validated_releases(entry: dict[str, Any]) -> dict[str, dict[str, Any]]:
    if "releases" not in entry:
        return {}
    pack_id = entry.get("id", "<unknown>")
    releases = entry["releases"]
    if not isinstance(releases, dict):
        raise PresetError(f"Preset '{pack_id}' has an invalid releases mapping.")
    current = entry.get("version")
    if not isinstance(current, str) or not current.strip():
        raise PresetError(f"Preset '{pack_id}' has releases but no current version.")
    try:
        current_version = Version(current)
    except InvalidVersion:
        raise PresetError(
            f"Preset '{pack_id}' has invalid current version '{current}'."
        ) from None

    seen = {current_version}
    for release_version, record in releases.items():
        if not isinstance(release_version, str) or not release_version.strip():
            raise PresetError(f"Preset '{pack_id}' has an invalid release version key.")
        try:
            parsed = Version(release_version)
        except InvalidVersion:
            raise PresetError(
                f"Preset '{pack_id}' has invalid release version '{release_version}'."
            ) from None
        if parsed in seen:
            raise PresetError(
                f"Preset '{pack_id}' repeats release version '{release_version}'."
            )
        seen.add(parsed)
        if not isinstance(record, dict):
            raise PresetError(
                f"Preset '{pack_id}' release '{release_version}' must be an object."
            )
        if any(
            field in record
            for field in (
                "id",
                "version",
                "releases",
                "_catalog_name",
                "_install_allowed",
            )
        ):
            raise PresetError(
                f"Preset '{pack_id}' release '{release_version}' contains reserved fields."
            )
        if (
            not isinstance(record.get("download_url"), str)
            or not record["download_url"].strip()
        ):
            raise PresetError(
                f"Preset '{pack_id}' release '{release_version}' needs a download_url."
            )
        if not is_https_or_localhost_http(record["download_url"]):
            raise PresetError(
                f"Preset '{pack_id}' release '{release_version}' has an invalid download_url."
            )
        digest = record.get("sha256")
        if isinstance(digest, str):
            digest = digest.strip()
            if digest[:7].lower() == "sha256:":
                digest = digest[7:].strip()
        if not isinstance(digest, str) or not _SHA256.fullmatch(digest):
            raise PresetError(
                f"Preset '{pack_id}' release '{release_version}' needs a SHA-256 digest."
            )
        for field in ("requires", "provides"):
            if field in record and not isinstance(record[field], dict):
                raise PresetError(
                    f"Preset '{pack_id}' release '{release_version}' has invalid {field}."
                )
        requires = record.get("requires", {})
        if "speckit_version" in requires:
            specifier = requires["speckit_version"]
            if not isinstance(specifier, str) or not specifier.strip():
                raise PresetError(
                    f"Preset '{pack_id}' release '{release_version}' has invalid requires.speckit_version."
                )
            try:
                SpecifierSet(specifier)
            except InvalidSpecifier:
                raise PresetError(
                    f"Preset '{pack_id}' release '{release_version}' has invalid requires.speckit_version."
                ) from None
        if "extensions" in requires:
            try:
                PresetManifest._validate_requires_extensions(requires["extensions"])
            except PresetValidationError as exc:
                raise PresetError(
                    f"Preset '{pack_id}' release '{release_version}' has {exc}"
                ) from exc
        if "bundled" in record and not isinstance(record["bundled"], bool):
            raise PresetError(
                f"Preset '{pack_id}' release '{release_version}' has invalid bundled."
            )
    return releases


def select_release(entry: dict[str, Any], version: str | None) -> dict[str, Any] | None:
    """Return current or exact historical metadata from the winning entry."""
    releases = _validated_releases(entry)
    current = entry.get("version")
    if version is None or version == current:
        return entry
    try:
        requested = Version(version)
    except (InvalidVersion, TypeError):
        return None
    if isinstance(current, str):
        try:
            if requested == Version(current):
                return entry
        except InvalidVersion:
            pass  # Legacy entries may use a non-PEP-440 current version.
    for advertised, record in releases.items():
        if requested == Version(advertised):
            common = {
                key: value for key, value in entry.items() if key not in _CURRENT_FIELDS
            }
            return {**common, **record, "version": advertised}
    return None


def available_versions(entry: dict[str, Any]) -> list[str]:
    """Return advertised current first, then historical versions descending."""
    releases = _validated_releases(entry)
    current = entry.get("version")
    if not isinstance(current, str) or not current:
        return []
    return [current, *sorted(releases, key=Version, reverse=True)]


===== ARQUIVO: src/specify_cli/presets/_commands.py =====
"""Typer command group and shared CLI infrastructure for ``specify preset``."""

from __future__ import annotations

import typer

from .._console import console
from .._download_security import read_response_limited as _read_response_limited

read_response_limited = _read_response_limited

preset_app = typer.Typer(
    name="preset",
    help="Manage spec-kit presets",
    add_completion=False,
)

# Lowest priority a user may request. Lower numbers win resolution, so the
# stack is anchored at 1 rather than 0 to leave no unreachable slot above the
# highest-precedence preset.
MINIMUM_PRESET_PRIORITY = 1


def _render_powershell_argv(argv: list[str]) -> str:
    """Render argv as a copy-pastable PowerShell command."""

    def quote_arg(arg: str) -> str:
        return "'" + arg.replace("'", "''") + "'"

    return "& " + " ".join(quote_arg(arg) for arg in argv)


def _validate_priority(priority: int) -> None:
    """Reject a non-positive priority before destructive work begins."""
    if priority < MINIMUM_PRESET_PRIORITY:
        console.print(
            "[red]Error:[/red] Priority must be a positive integer "
            f"({MINIMUM_PRESET_PRIORITY} or higher)"
        )
        raise typer.Exit(1)


def _warn_unmet_extension_dependencies(manager, manifest) -> None:
    """Preserve the legacy helper import path for external consumers."""
    from .command_add import _warn_unmet_extension_dependencies as implementation

    implementation(manager, manifest)


def preset_add(*args, **kwargs):
    """Preserve the legacy add-handler import path for external consumers."""
    from .command_add import preset_add as implementation

    return implementation(*args, **kwargs)


def preset_remove(*args, **kwargs):
    """Preserve the legacy remove-handler import path for external consumers."""
    from .command_remove import preset_remove as implementation

    return implementation(*args, **kwargs)


def preset_update(*args, **kwargs):
    """Preserve the legacy update-handler import path for external consumers."""
    from .command_update import preset_update as implementation

    return implementation(*args, **kwargs)


def register(app: typer.Typer) -> None:
    """Register preset commands on the parent application."""
    # Imports are intentionally ordered to preserve command help output.
    from . import command_list as _command_list
    from . import command_add as _command_add
    from . import command_remove as _command_remove
    from . import command_update as _command_update
    from . import command_search as _command_search
    from . import command_resolve as _command_resolve
    from . import command_info as _command_info
    from . import command_set_priority as _command_set_priority
    from . import command_enable as _command_enable
    from . import command_disable as _command_disable
    from .catalog import register as register_catalog

    _ = (
        _command_list,
        _command_add,
        _command_remove,
        _command_update,
        _command_search,
        _command_resolve,
        _command_info,
        _command_set_priority,
        _command_enable,
        _command_disable,
    )
    register_catalog(preset_app)
    app.add_typer(preset_app, name="preset")


===== ARQUIVO: src/specify_cli/presets/_manager.py =====
"""Preset installation, removal, and lifecycle coordination (private)."""

import hashlib
import json
import shutil
import tempfile
from pathlib import Path
from typing import Any, Dict, List, Optional, Set

from packaging import version as pkg_version
from packaging.specifiers import InvalidSpecifier, SpecifierSet

from .._download_security import safe_extract_archive
from .._init_options import is_ai_skills_enabled, resolve_active_agent_for_registration
from .._install_ignore import load_install_ignore
from .._utils import version_satisfies
from ..extensions import REINSTALL_COMMAND, normalize_priority
from ..shared_infra import (
    _ensure_safe_shared_destination,
    _ensure_safe_shared_directory,
    _write_shared_bytes,
    _write_shared_text,
)
from ._manager_commands import _PresetCommandMethods
from ._manager_skills import _PresetSkillMethods
from ._manifest import (
    PresetCompatibilityError,
    PresetError,
    PresetManifest,
    PresetValidationError,
)
from ._registry import PresetRegistry
from ._resolver import PresetResolver

_CONSTITUTION_PROVENANCE_FILE = ".constitution-template.json"
_CONSTITUTION_SYNC_PRESET_ID = "constitution-sync"


def _content_sha256(content: bytes) -> str:
    return hashlib.sha256(content).hexdigest()


def _is_comparable_version(value: str) -> bool:
    """Return whether a recorded version can be evaluated against a specifier.

    ``version_satisfies()`` answers "does not satisfy" for an unparseable
    version, which is indistinguishable from a genuine mismatch. Callers that
    need to tell those apart check here first.
    """
    try:
        pkg_version.Version(value)
    except pkg_version.InvalidVersion:
        return False
    return True


def _constitution_is_generated(
    project_root: Path,
    memory_constitution: Path,
    resolver: "PresetResolver",
) -> bool:
    """Return whether the live constitution is an unchanged generated file."""
    _ensure_safe_shared_destination(project_root, memory_constitution)
    content = memory_constitution.read_bytes()
    provenance = memory_constitution.parent / _CONSTITUTION_PROVENANCE_FILE
    _ensure_safe_shared_destination(project_root, provenance)

    if provenance.exists():
        try:
            metadata = json.loads(provenance.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, UnicodeDecodeError):
            return False
        return (
            isinstance(metadata, dict)
            and metadata.get("sha256") == _content_sha256(content)
        )

    # Older projects have no provenance sidecar. Only the immutable bundled or
    # source-checkout core template is safe to treat as generated.
    core = resolver._find_bundled_core(
        "constitution-template", "template", ".md"
    )
    return core is not None and core.read_bytes() == content


def _constitution_provenance_matches_preset(
    project_root: Path,
    memory_constitution: Path,
    pack_id: str,
    pack_version: str,
) -> bool:
    """Return whether provenance identifies a preset as the materialized source."""
    provenance = memory_constitution.parent / _CONSTITUTION_PROVENANCE_FILE
    if not provenance.parent.exists():
        return False
    _ensure_safe_shared_destination(project_root, provenance)
    if not provenance.exists():
        return False
    try:
        metadata = json.loads(provenance.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError, UnicodeDecodeError):
        return False
    return (
        isinstance(metadata, dict)
        and metadata.get("source") == f"{pack_id} v{pack_version}"
    )


def _materialize_constitution_template(
    project_root: Path,
    memory_constitution: Path,
) -> str | None:
    """Materialize constitution-template content into memory/constitution.md.

    Returns:
        "copied" when the winning layer is ``replace`` and the source file is
        copied verbatim; "composed" when a composing strategy is materialized
        via ``resolve_content``; ``None`` when no constitution template resolves.
    """
    resolver = PresetResolver(project_root)
    layers = resolver.collect_all_layers("constitution-template", "template")
    if not layers:
        return None

    top_layer = layers[0]
    if top_layer["strategy"] == "replace":
        content = top_layer["path"].read_bytes()
        result = "copied"
    else:
        composed_content = resolver.resolve_content("constitution-template", "template")
        if composed_content is None:
            return None
        content = composed_content.encode("utf-8")
        result = "composed"

    _ensure_safe_shared_directory(project_root, memory_constitution.parent)
    _write_shared_bytes(project_root, memory_constitution, content)
    provenance = memory_constitution.parent / _CONSTITUTION_PROVENANCE_FILE
    _write_shared_text(
        project_root,
        provenance,
        json.dumps(
            {
                "sha256": _content_sha256(content),
                "source": top_layer["source"],
            },
            indent=2,
        )
        + "\n",
    )
    return result


class PresetManager(_PresetCommandMethods, _PresetSkillMethods):
    """Manages preset lifecycle: installation, removal, updates."""

    def __init__(self, project_root: Path):
        """Initialize preset manager.

        Args:
            project_root: Path to project root directory
        """
        self.project_root = project_root
        self.presets_dir = project_root / ".specify" / "presets"
        self.registry = PresetRegistry(self.presets_dir)

    def _command_registrar(self):
        from ..agents import CommandRegistrar
        return CommandRegistrar(self.project_root, include_generic=False)

    def check_compatibility(
        self,
        manifest: PresetManifest,
        speckit_version: str
    ) -> bool:
        """Check if preset is compatible with current spec-kit version.

        Args:
            manifest: Preset manifest
            speckit_version: Current spec-kit version

        Returns:
            True if compatible

        Raises:
            PresetCompatibilityError: If pack is incompatible
        """
        required = manifest.requires_speckit_version
        # Defense in depth: the manifest validator now rejects a non-string
        # requires.speckit_version, but this method is public and also reachable
        # with a hand-built manifest object. ``InvalidSpecifier`` alone does not
        # cover a non-string -- scalars raise TypeError from the constructor, and
        # a list/dict is iterable so it constructs here and only breaks inside
        # .contains(). Reject up front so this always reports a
        # PresetCompatibilityError.
        if not isinstance(required, str):
            raise PresetCompatibilityError(
                "Invalid version specifier: expected a string, got "
                f"{type(required).__name__} ({required!r})"
            )
        try:
            SpecifierSet(required)  # Just to validate
        except InvalidSpecifier:
            raise PresetCompatibilityError(f"Invalid version specifier: {required}")

        if not version_satisfies(speckit_version, required):
            raise PresetCompatibilityError(
                f"Preset requires spec-kit {required}, "
                f"but {speckit_version} is installed.\n"
                f"Upgrade spec-kit with: {REINSTALL_COMMAND}"
            )

        return True

    def find_unmet_extension_dependencies(
        self,
        manifest: PresetManifest
    ) -> List[Dict[str, Any]]:
        """Find declared extension dependencies that are not satisfied.

        Reports rather than raises. A preset whose overrides call into an
        extension is written to degrade safely -- without the extension the
        core workflow still runs -- so a missing dependency is a warning, not
        an install failure. See issue #4231.

        Args:
            manifest: Preset manifest to inspect

        Returns:
            One entry per unsatisfied dependency, each with ``id``, the
            requested ``version`` specifier (``None`` when unconstrained), the
            ``installed`` version (``None`` when absent or unusable), and a
            ``reason`` of ``"missing"``, ``"corrupt"``, ``"stale"``,
            ``"disabled"``, or ``"version"``. Optional dependencies
            (``required: false``) are never reported.

            An unreadable registry yields no results rather than raising, since
            this runs after the install has already succeeded.

            A registry version that cannot be parsed is treated as
            uncomparable, not as a mismatch: the extension is installed and
            usable, and only its recorded version is unreadable. An extension
            present on disk but absent from the registry is likewise treated as
            satisfied, because resolution admits unregistered directories.
        """
        # Defense in depth, mirroring check_compatibility(): this method is
        # public and also reachable with a hand-built manifest object that
        # predates this field. A manifest without it declares nothing.
        candidates = getattr(manifest, "requires_extensions", None)
        if not isinstance(candidates, list):
            return []

        # Collapse exact repeats so a manifest naming the same dependency twice
        # warns once. Two entries for one id with *different* constraints are
        # kept, since both genuinely have to hold.
        declared: List[Dict[str, Any]] = []
        seen: Set[tuple] = set()
        for dep in candidates:
            if not isinstance(dep, dict) or not dep.get("required", True):
                continue
            key = (dep.get("id"), dep.get("version"))
            if key in seen:
                continue
            seen.add(key)
            declared.append(dep)
        if not declared:
            return []

        extensions_dir = self.project_root / ".specify" / "extensions"
        try:
            from . import ExtensionRegistry

            registry = ExtensionRegistry(extensions_dir)
            registered_ids = registry.keys()
            registry_corrupt = registry.is_corrupt()
        except OSError:
            # Both reads can raise: _load() recovers from malformed content but
            # deliberately lets OSError through, and is_corrupt() re-reads the
            # file. This check runs *after* the install has completed, and
            # preset_add only handles preset-domain errors, so letting that
            # escape would turn a finished install into a traceback over a
            # warning. An unreadable registry simply cannot be inspected.
            return []

        unmet: List[Dict[str, Any]] = []

        for dep in declared:
            metadata = registry.get(dep["id"])
            if metadata is None:
                # An absent registry entry does not mean the extension is
                # unusable. _get_all_extensions_by_priority() admits a safe
                # on-disk directory as an unregistered extension at implicit
                # priority 10, so it resolves and the preset works -- but only
                # when the registry is readable, since a corrupt one makes that
                # path fail closed and contribute nothing.
                #
                # get() returns None for a corrupted (non-dict) entry as well as
                # an absent one, but keys() retains corrupted ids -- both so
                # resolution does not re-admit their directories as
                # unregistered, and because is_installed() still counts them, so
                # a plain `extension add` would be refused as already installed.
                # That is a different state from absent, and needs a different
                # remedy.
                if dep["id"] in registered_ids:
                    unmet.append({**dep, "installed": None, "reason": "corrupt"})
                    continue
                if (
                    (extensions_dir / dep["id"]).is_dir()
                    and PresetResolver._is_safe_registry_id(dep["id"])
                    and not registry_corrupt
                ):
                    # Unregistered means no recorded version, so a constraint
                    # cannot be evaluated -- uncomparable, not unsatisfied.
                    continue
                unmet.append({**dep, "installed": None, "reason": "missing"})
                continue

            installed_version = metadata.get("version")
            installed_version = (
                installed_version if isinstance(installed_version, str) else None
            )

            # A registry entry is not proof the extension can contribute. If
            # its directory is gone, PresetResolver skips it outright (both
            # template lookup and layer collection guard on ``is_dir()``), so
            # the preset is as inert as if it were never installed -- but the
            # surviving entry would otherwise read as satisfied.
            if not (extensions_dir / dep["id"]).is_dir():
                unmet.append(
                    {**dep, "installed": installed_version, "reason": "stale"}
                )
                continue

            # A disabled extension is registered but contributes nothing:
            # resolution skips it (see _collect_extension_layers), so the
            # preset is just as inert as if it were absent. Report it before
            # any version check -- enabling it is the prerequisite, and the
            # version may well be fine once it is.
            if not metadata.get("enabled", True):
                unmet.append(
                    {**dep, "installed": installed_version, "reason": "disabled"}
                )
                continue

            constraint = dep["version"]
            if not constraint:
                continue

            # A version that cannot be compared is not a mismatch. Absent or
            # non-string is one way to be unusable; an unparseable string such
            # as "unknown" is another, and version_satisfies() cannot tell them
            # apart -- it catches InvalidVersion and returns False, which would
            # report a mismatch against a version nobody can evaluate. Check
            # parseability up front so only real comparisons reach the warning.
            if installed_version is None or not _is_comparable_version(installed_version):
                continue
            if not version_satisfies(installed_version, constraint):
                unmet.append(
                    {**dep, "installed": installed_version, "reason": "version"}
                )

        return unmet

    def install_from_directory(
        self,
        source_dir: Path,
        speckit_version: str,
        priority: int = 10,
        force: bool = False,
        *,
        catalog_name: str | None = None,
    ) -> PresetManifest:
        """Install preset from a local directory.

        Args:
            source_dir: Path to preset directory
            speckit_version: Current spec-kit version
            priority: Resolution priority (lower = higher precedence, default 10)
            force: If True and the preset is already installed, remove it first

        Returns:
            Installed preset manifest

        Raises:
            PresetValidationError: If manifest is invalid or priority is invalid
            PresetCompatibilityError: If pack is incompatible
        """
        # Validate priority
        if priority < 1:
            raise PresetValidationError("Priority must be a positive integer (1 or higher)")

        manifest_path = source_dir / "preset.yml"
        manifest = PresetManifest(manifest_path)

        self.check_compatibility(manifest, speckit_version)

        from ..integrations._file_changes import after_file_change, before_file_change, changing_file

        dest_dir = self.presets_dir / manifest.id
        installed = self.registry.is_installed(manifest.id)
        if installed and not force:
            raise PresetError(
                f"Preset '{manifest.id}' is already installed. "
                f"Use 'specify preset remove {manifest.id}' first."
            )
        # Validate before remove() changes registry/agent artifacts or deleting
        # an unregistered destination left behind by an earlier installation.
        ignore_fn = load_install_ignore(source_dir, ".presetignore", PresetValidationError)
        before_file_change(dest_dir, removal=True)
        try:
            if installed:
                self.remove(manifest.id)
            if dest_dir.exists():
                shutil.rmtree(dest_dir)
            shutil.copytree(source_dir, dest_dir, ignore=ignore_fn)
        finally:
            after_file_change(dest_dir)

        # Pre-register the preset so that composition resolution can see it
        # in the priority stack when resolving composed command content.
        normalized_catalog_name = (
            catalog_name.strip() if isinstance(catalog_name, str) else ""
        )
        source = (
            {"kind": "catalog", "catalog": normalized_catalog_name}
            if normalized_catalog_name
            else "local"
        )
        self.registry.add(manifest.id, {
            "version": manifest.version,
            "source": source,
            "manifest_hash": manifest.get_hash(),
            "enabled": True,
            "priority": priority,
            "registered_commands": {},
            "registered_skills": {},
        })

        registered_commands: Dict[str, List[str]] = {}
        registered_skills: Dict[str, List[str]] = {}
        try:
            # Register command overrides with AI agents and persist the result
            # immediately so cleanup can recover even if installation stops
            # before later phases complete.
            registered_commands = self._register_commands(manifest, dest_dir)
            self.registry.update(manifest.id, {
                "registered_commands": registered_commands,
            })

            # Update corresponding skills when skills mode was previously used
            # and persist that result as well.
            registered_skills = self._register_skills(manifest, dest_dir)
            self.registry.update(manifest.id, {
                "registered_skills": registered_skills,
            })
        except Exception:
            # Roll back all side effects. _register_skills persists each
            # successful write immediately, so reload that partial map when
            # a later template fails before the call can return.
            if registered_commands:
                self._unregister_commands(registered_commands)
            persisted_metadata = self.registry.get(manifest.id) or {}
            persisted_skills = persisted_metadata.get(
                "registered_skills", registered_skills
            )
            if persisted_skills:
                self._unregister_skills(
                    persisted_skills, dest_dir, restore_from_bundled_core=True
                )
            try:
                if dest_dir.exists():
                    with changing_file(dest_dir, removal=True):
                        shutil.rmtree(dest_dir)
            except OSError:
                pass  # best-effort cleanup; don't mask the original error
            self.registry.remove(manifest.id)
            raise

        # Reconcile all affected commands from the full priority stack so that
        # install order doesn't determine the winning command file.
        cmd_names = [
            t["name"]
            for t in manifest.templates
            if t.get("type") == "command"
        ]
        if cmd_names:
            try:
                self._reconcile_composed_commands(cmd_names)
                self._reconcile_skills(cmd_names)
            except Exception as exc:
                import warnings
                warnings.warn(
                    f"Post-install reconciliation failed for {manifest.id}: {exc}. "
                    f"Agent command files may not reflect the current priority stack.",
                    stacklevel=2,
                )

        # TODO: constitution-sync is a named preset with core-owned side effects.
        # Give synchronization an explicit owner without changing its opt-in
        # behavior or overwriting authored constitutions.
        # Materialize constitution-template changes only for projects that opt
        # into the constitution-sync preset. The core /constitution command
        # resolves this template on demand; constitution-sync preserves the
        # previous install-time behavior for teams that want reviewed snapshots.
        self._seed_constitution_from_preset(manifest, dest_dir)

        return manifest

    def _seed_constitution_from_preset(
        self, manifest: PresetManifest, preset_dir: Path
    ) -> None:
        """Seed memory/constitution.md when constitution-sync opts into snapshots.

        Installing constitution-sync itself materializes the currently resolved
        stack. Later preset installs only reconcile when they provide a
        ``constitution-template``. Authored constitutions are never overwritten.
        """
        provides_constitution = manifest.id == _CONSTITUTION_SYNC_PRESET_ID or any(
            t.get("type") == "template" and t.get("name") == "constitution-template"
            for t in manifest.templates
        ) or any(
            (preset_dir / relative_path).is_file()
            for relative_path in (
                "templates/constitution-template.md",
                "constitution-template.md",
            )
        )
        if not provides_constitution:
            return

        self.reconcile_constitution(
            f"Failed to seed constitution from preset {manifest.id}",
            create_if_missing=True,
        )

    def reconcile_constitution(
        self, failure_context: str, *, create_if_missing: bool = False
    ) -> None:
        """Reconcile an opted-in generated constitution without failing a change."""
        try:
            self._reconcile_constitution(create_if_missing=create_if_missing)
        except (OSError, UnicodeDecodeError, PresetValidationError, ValueError) as exc:
            import warnings

            warnings.warn(
                f"{failure_context}: {exc}.",
                stacklevel=2,
            )

    def _reconcile_constitution(self, *, create_if_missing: bool = False) -> None:
        """Materialize the winning layer when constitution-sync is enabled."""
        sync_metadata = self.registry.get(_CONSTITUTION_SYNC_PRESET_ID)
        if sync_metadata is None or not sync_metadata.get("enabled", True):
            return

        memory_constitution = (
            self.project_root / ".specify" / "memory" / "constitution.md"
        )
        if not memory_constitution.exists() and not create_if_missing:
            return
        resolver = PresetResolver(self.project_root)
        if memory_constitution.exists() and not _constitution_is_generated(
            self.project_root, memory_constitution, resolver
        ):
            return
        _materialize_constitution_template(self.project_root, memory_constitution)

    def install_from_archive(
        self,
        archive_path: Path,
        speckit_version: str,
        priority: int = 10,
        force: bool = False,
        *,
        catalog_name: str | None = None,
        expected_id: str | None = None,
        expected_version: str | None = None,
    ) -> PresetManifest:
        """Install a preset from a supported archive.

        Args:
            archive_path: Path to a .zip, .tar.gz, or .tgz archive
            speckit_version: Current spec-kit version
            priority: Resolution priority (lower = higher precedence, default 10)
            force: If True and the preset is already installed, remove it first

        Returns:
            Installed preset manifest

        Raises:
            PresetValidationError: If manifest is invalid or priority is invalid
            PresetCompatibilityError: If pack is incompatible
        """
        # Validate priority early
        if priority < 1:
            raise PresetValidationError("Priority must be a positive integer (1 or higher)")

        with tempfile.TemporaryDirectory() as tmpdir:
            temp_path = Path(tmpdir)

            safe_extract_archive(
                archive_path,
                temp_path,
                error_type=PresetValidationError,
            )

            pack_dir = temp_path
            manifest_path = pack_dir / "preset.yml"

            if not manifest_path.exists():
                subdirs = [d for d in temp_path.iterdir() if d.is_dir()]
                if len(subdirs) == 1:
                    pack_dir = subdirs[0]
                    manifest_path = pack_dir / "preset.yml"

            if not manifest_path.exists():
                raise PresetValidationError(
                    "No preset.yml found in archive"
                )

            if expected_id is not None or expected_version is not None:
                manifest = PresetManifest(manifest_path)
                if expected_id is not None and manifest.id != expected_id:
                    raise PresetValidationError(
                        f"Preset archive ID '{manifest.id}' does not match catalog ID '{expected_id}'."
                    )
                if expected_version is not None:
                    try:
                        matches_version = (
                            pkg_version.Version(manifest.version)
                            == pkg_version.Version(expected_version)
                        )
                    except (pkg_version.InvalidVersion, TypeError):
                        raise PresetValidationError(
                            f"Invalid expected catalog version: {expected_version!r}"
                        ) from None
                    if not matches_version:
                        raise PresetValidationError(
                            f"Preset archive version '{manifest.version}' does not match catalog version '{expected_version}'."
                        )

            return self.install_from_directory(
                pack_dir,
                speckit_version,
                priority,
                force=force,
                catalog_name=catalog_name,
            )

    def install_from_zip(
        self,
        zip_path: Path,
        speckit_version: str,
        priority: int = 10,
        force: bool = False,
        *,
        catalog_name: str | None = None,
        expected_id: str | None = None,
        expected_version: str | None = None,
    ) -> PresetManifest:
        """Backward-compatible wrapper for archive installation."""
        return self.install_from_archive(
            zip_path,
            speckit_version,
            priority,
            force=force,
            catalog_name=catalog_name,
            expected_id=expected_id,
            expected_version=expected_version,
        )

    def remove(self, pack_id: str) -> bool:
        """Remove an installed preset.

        Args:
            pack_id: Preset ID

        Returns:
            True if pack was removed
        """
        if not self.registry.is_installed(pack_id):
            return False

        metadata = self.registry.get(pack_id)
        # Restore original skills when preset is removed
        registered_skills = metadata.get("registered_skills", []) if metadata else []
        if isinstance(registered_skills, list) and registered_skills:
            # Legacy flat-list registries predate per-agent provenance
            # tracking. Migration to the per-agent dict form previously
            # only happened during a rescaffold (register_enabled_presets_
            # for_agent); if the *first* post-upgrade operation is instead
            # `preset remove` (no intervening use/upgrade), the legacy
            # branch of _unregister_skills restores only the currently
            # active agent's directory, leaving this preset's overrides in
            # every previously active agent's directory orphaned. Infer
            # real per-agent ownership from the on-disk preset marker now,
            # while pack_id is still known, and hand the resulting mapping
            # through the same dict-based cleanup path already used for
            # non-legacy registries (#2948).
            from .. import load_init_options

            init_opts = load_init_options(self.project_root)
            fallback_agent = init_opts.get("ai") if isinstance(init_opts, dict) else None
            if not isinstance(fallback_agent, str):
                fallback_agent = ""
            registered_skills = self._infer_legacy_skill_provenance(
                [name for name in registered_skills if isinstance(name, str)],
                pack_id,
                fallback_agent=fallback_agent,
            )
        registered_commands = metadata.get("registered_commands", {}) if metadata else {}
        pack_dir = self.presets_dir / pack_id

        # Record which historical agents this preset's registered_commands
        # actually targeted, *before* any filtering below, so post-removal
        # reconciliation can restore a surviving lower-priority preset's
        # override into every one of those directories too — not only the
        # currently active agent's. Without this, removing a preset that
        # was rendered under a previously-active (now inactive) agent
        # deletes that agent's command file via _unregister_commands below,
        # but active-only reconciliation would only recreate the surviving
        # winner for the current agent, leaving the inactive integration
        # with a missing/stale file (#2948).
        try:
            _CommandRegistrarForScope = self._command_registrar()
        except ImportError:
            _CommandRegistrarForScope = None
        affected_command_agents = {
            agent_name
            for agent_name in registered_commands
            if _CommandRegistrarForScope is None
            or _CommandRegistrarForScope.AGENT_CONFIGS.get(agent_name, {}).get("extension") != "/SKILL.md"
        }

        # Collect ALL command names before filtering for reconciliation,
        # so commands registered only for skill-based agents are also
        # reconciled. Every command-type template's primary name is added
        # unconditionally (not just aliases) since ai_skills-mode presets
        # never populate registered_commands for command-backed
        # integrations (see _register_commands's ai_skills guard) — without
        # this, removing a skills-mode preset that overrides a command no
        # other preset registered "the normal way" would skip reconciliation
        # entirely and _unregister_skills would restore core/extension
        # content instead of a surviving lower-priority preset's override.
        removed_cmd_names = set()
        removed_constitution = any(
            path.exists()
            for path in (
                pack_dir / "templates" / "constitution-template.md",
                pack_dir / "constitution-template.md",
            )
        )
        if metadata and isinstance(metadata.get("version"), str):
            memory_constitution = (
                self.project_root / ".specify" / "memory" / "constitution.md"
            )
            removed_constitution = removed_constitution or (
                _constitution_provenance_matches_preset(
                    self.project_root,
                    memory_constitution,
                    pack_id,
                    metadata["version"],
                )
            )
        for cmd_names in registered_commands.values():
            removed_cmd_names.update(cmd_names)
        manifest_path = pack_dir / "preset.yml"
        if manifest_path.exists():
            try:
                manifest = PresetManifest(manifest_path)
                for tmpl in manifest.templates:
                    if (
                        tmpl.get("type") == "template"
                        and tmpl.get("name") == "constitution-template"
                    ):
                        removed_constitution = True
                    if tmpl.get("type") == "command":
                        name = tmpl.get("name")
                        if isinstance(name, str):
                            removed_cmd_names.add(name)
                        for alias in tmpl.get("aliases", []):
                            if isinstance(alias, str):
                                removed_cmd_names.add(alias)
            except PresetValidationError:
                # Invalid manifest — skip alias extraction; primary command
                # names from registered_commands are still unregistered.
                pass

        affected_skill_dirs: Dict[
            Path, tuple[Optional[str], List[str]]
        ] = {}
        if registered_skills:
            restorable_skills = registered_skills
            # A skill tracked for a command-backed agent whose ai_skills is
            # now off is a leftover from a partially failed skills→command
            # toggle. Restoring it via _unregister_skills (and letting
            # _reconcile_skills reapply a surviving lower preset through
            # extra_skills_dirs) would hand the active command-mode agent a
            # skill artifact it must not have — its current representation
            # is the command file handled via registered_commands above.
            # Delete the preset-owned skill instead and keep its directory
            # out of restoration/reconciliation entirely (#2948). Inactive
            # agents' entries still restore as before.
            # The legacy branch above locally imports load_init_options,
            # shadowing the module-level name for this whole function.
            from .._init_options import load_init_options as _load_init_options

            resolved_active = resolve_active_agent_for_registration(
                self.project_root
            )
            if (
                isinstance(registered_skills, dict)
                and isinstance(resolved_active, str)
                and resolved_active in registered_skills
                and _CommandRegistrarForScope is not None
                and _CommandRegistrarForScope.AGENT_CONFIGS.get(
                    resolved_active, {}
                ).get("extension") != "/SKILL.md"
                and not is_ai_skills_enabled(
                    _load_init_options(self.project_root)
                )
            ):
                raw_names = registered_skills.get(resolved_active)
                stale_names = [
                    name
                    for name in (
                        raw_names if isinstance(raw_names, list) else []
                    )
                    if isinstance(name, str)
                ]
                restorable_skills = {
                    agent_name: names
                    for agent_name, names in registered_skills.items()
                    if agent_name != resolved_active
                }
                if stale_names:
                    self._delete_agent_preset_skills(
                        resolved_active, stale_names, pack_id
                    )
            override_sources = {
                skill_name: f"override:{command_name}"
                for command_name in removed_cmd_names
                for skill_name in self._skill_names_for_command(command_name)
            }
            affected_skill_dirs = self._unregister_skills(
                restorable_skills,
                pack_dir,
                additional_owned_sources=override_sources,
                restore_from_bundled_core=True,
            )
            try:
                CommandRegistrar = self._command_registrar()
            except ImportError:
                CommandRegistrar = None
            if CommandRegistrar is not None:
                skill_coverage = (
                    registered_skills
                    if isinstance(registered_skills, dict)
                    else {}
                )
                commands_to_unregister: Dict[str, List[str]] = {}
                for agent_name, cmd_names in registered_commands.items():
                    is_native_skill_agent = (
                        CommandRegistrar.AGENT_CONFIGS.get(
                            agent_name, {}
                        ).get("extension")
                        == "/SKILL.md"
                    )
                    if not is_native_skill_agent:
                        commands_to_unregister[agent_name] = cmd_names
                        continue

                    raw_skill_names = skill_coverage.get(agent_name, [])
                    covered_skill_names = {
                        name
                        for name in (
                            raw_skill_names
                            if isinstance(raw_skill_names, list)
                            else []
                        )
                        if isinstance(name, str)
                    }
                    uncovered_commands = [
                        cmd_name
                        for cmd_name in cmd_names
                        if not isinstance(cmd_name, str)
                        or covered_skill_names.isdisjoint(
                            self._skill_names_for_command(cmd_name)
                        )
                    ]
                    if uncovered_commands:
                        commands_to_unregister[agent_name] = (
                            uncovered_commands
                        )
                registered_commands = commands_to_unregister

        # Unregister non-skill command files from AI agents.
        if registered_commands:
            self._unregister_commands(registered_commands)

        if pack_dir.exists():
            shutil.rmtree(pack_dir)

        self.registry.remove(pack_id)

        # Reconcile: if other presets still provide these commands,
        # re-resolve from the remaining stack so the next layer takes effect.
        if removed_cmd_names:
            try:
                self._reconcile_composed_commands(
                    list(removed_cmd_names), extra_agents=affected_command_agents
                )
                self._reconcile_skills(
                    list(removed_cmd_names), extra_skills_dirs=affected_skill_dirs
                )
            except Exception as exc:
                import warnings
                warnings.warn(
                    f"Post-removal reconciliation failed for {pack_id}: {exc}. "
                    f"Agent command files may be stale; reinstall affected presets "
                    f"or run 'specify preset add' to refresh.",
                    stacklevel=2,
                )

        if removed_constitution:
            try:
                self._reconcile_constitution()
            except (OSError, UnicodeDecodeError, PresetValidationError, ValueError) as exc:
                import warnings

                warnings.warn(
                    f"Post-removal constitution reconciliation failed for {pack_id}: "
                    f"{exc}. The live constitution may be stale.",
                    stacklevel=2,
                )

        return True

    def list_installed(self) -> List[Dict[str, Any]]:
        """List all installed presets with metadata.

        Returns:
            List of preset metadata dictionaries
        """
        result = []

        for pack_id, metadata in self.registry.list().items():
            # Ensure metadata is a dictionary to avoid AttributeError when using .get()
            if not isinstance(metadata, dict):
                metadata = {}
            pack_dir = self.presets_dir / pack_id
            manifest_path = pack_dir / "preset.yml"

            try:
                manifest = PresetManifest(manifest_path)
                provided_counts = {"commands": 0, "templates": 0, "scripts": 0, "hooks": 0}
                for template in manifest.templates:
                    provided_counts[f"{template['type']}s"] += 1
                author = manifest.author
                result.append({
                    "id": pack_id,
                    "name": manifest.name,
                    "version": metadata.get("version", manifest.version),
                    "description": manifest.description,
                    "enabled": metadata.get("enabled", True),
                    "installed_at": metadata.get("installed_at"),
                    "template_count": len(manifest.templates),
                    "tags": manifest.tags,
                    "priority": normalize_priority(metadata.get("priority")),
                    "_json_author": author if isinstance(author, str) and author else None,
                    "_json_source": metadata.get("source"),
                    "_json_provides": provided_counts,
                })
            except PresetValidationError:
                result.append({
                    "id": pack_id,
                    "name": pack_id,
                    "version": metadata.get("version", "unknown"),
                    "description": "⚠️ Corrupted preset",
                    "enabled": False,
                    "installed_at": metadata.get("installed_at"),
                    "template_count": 0,
                    "tags": [],
                    "priority": normalize_priority(metadata.get("priority")),
                    "_json_author": None,
                    "_json_source": metadata.get("source"),
                    "_json_provides": {"commands": 0, "templates": 0, "scripts": 0, "hooks": 0},
                })

        return result

    def get_pack(self, pack_id: str) -> Optional[PresetManifest]:
        """Get manifest for an installed preset.

        Args:
            pack_id: Preset ID

        Returns:
            Preset manifest or None if not installed
        """
        if not self.registry.is_installed(pack_id):
            return None

        pack_dir = self.presets_dir / pack_id
        manifest_path = pack_dir / "preset.yml"

        try:
            return PresetManifest(manifest_path)
        except PresetValidationError:
            return None


===== ARQUIVO: src/specify_cli/presets/_manager_commands.py =====
"""Agent command registration and reconciliation for installed presets."""

import copy
from pathlib import Path
from typing import TYPE_CHECKING, Any, Dict, List, Optional, Set

if TYPE_CHECKING:
    from ..agents import CommandRegistrar


from .._init_options import (
    MISSING_INIT_OPTIONS_FILE,
    is_ai_skills_enabled,
    load_init_options,
    resolve_active_agent_for_registration,
)
from ..extensions import ExtensionRegistry
from ..integrations._file_changes import write_text as _write_text
from ._manifest import PresetManifest
from ._resolver import PresetResolver


def _substitute_core_template(
    body: str,
    cmd_name: str,
    project_root: "Path",
    registrar: "CommandRegistrar",
) -> "tuple[str, dict]":
    """Substitute {CORE_TEMPLATE} with the body of the installed core command template.

    Args:
        body: Preset command body (may contain {CORE_TEMPLATE} placeholder).
        cmd_name: Full command name (e.g. "speckit.git.feature" or "speckit.specify").
        project_root: Project root path.
        registrar: CommandRegistrar instance for parse_frontmatter.

    Returns:
        A tuple of (body, core_frontmatter) where body has {CORE_TEMPLATE} replaced
        by the core template body and core_frontmatter holds the core template's parsed
        frontmatter (so callers can inherit scripts/agent_scripts from it).  Both are
        unchanged / empty when the placeholder is absent or the core template file does
        not exist or cannot be read.
    """
    if "{CORE_TEMPLATE}" not in body:
        return body, {}

    # Derive the short name (strip "speckit." prefix) used by core command templates.
    short_name = cmd_name
    if short_name.startswith("speckit."):
        short_name = short_name[len("speckit."):]

    resolver = PresetResolver(project_root)
    # Resolution order for the core template:
    # 1. resolve_core(cmd_name) — covers tier-1 project overrides and tier-3/4
    #    name-based lookup (file named <cmd_name>.md).  Checked first so that a
    #    local override always wins, even for extension commands.
    # 2. resolve_extension_command_via_manifest(cmd_name) — manifest-based tier-3
    #    fallback for extension commands whose file is named differently from the
    #    command name (e.g. speckit.selftest.extension → commands/selftest.md).
    # 3. resolve_core(short_name) — core template fallback using the unprefixed
    #    name (e.g. specify → templates/commands/specify.md).
    # resolve_core() skips installed presets (tier 2) to prevent accidental nesting
    # where another preset's wrap output is mistaken for the real core.
    core_file = (
        resolver.resolve_core(cmd_name, "command")
        or resolver.resolve_extension_command_via_manifest(cmd_name)
        or resolver.resolve_core(short_name, "command")
    )
    if core_file is None:
        return body, {}

    # Treat an unreadable/undecodable core template like a missing one so a
    # single corrupted project override cannot crash command registration —
    # the wrap-strategy callers already skip an unreadable preset source with
    # a warning (CommandRegistrar.register_pack).
    try:
        core_content = core_file.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        import warnings

        warnings.warn(
            f"Ignoring core template for command '{cmd_name}': could not read "
            f"'{core_file.name}' ({exc.__class__.__name__}: {exc}).",
            stacklevel=2,
        )
        return body, {}

    core_frontmatter, core_body = registrar.parse_frontmatter(core_content)
    return body.replace("{CORE_TEMPLATE}", core_body), core_frontmatter


class _PresetCommandMethods:
    """Command artifact methods shared through PresetManager's lifecycle state."""

    def _register_commands(
        self,
        manifest: PresetManifest,
        preset_dir: Path
    ) -> Dict[str, List[str]]:
        """Register preset command overrides with all detected AI agents.

        Scans the preset's templates for type "command", reads each command
        file, and writes it to every detected agent directory using the
        CommandRegistrar from the agents module.

        When a command uses a composition strategy (prepend, append, wrap),
        the content is composed with the lower-priority command before
        registration.

        Args:
            manifest: Preset manifest
            preset_dir: Installed preset directory

        Returns:
            Dictionary mapping agent names to lists of registered command names
        """
        command_templates = [
            t for t in manifest.templates if t.get("type") == "command"
        ]
        if not command_templates:
            return {}

        # A preset command template always ships its own body, so it is
        # self-contained and scaffolds regardless of whether any similarly
        # named extension is installed. Namespaced names (speckit.<ns>.<cmd>)
        # are treated exactly like short names (speckit.<cmd>) — they are NOT
        # filtered out just because ``.specify/extensions/<ns>/`` is absent.
        # The only command that cannot be materialized is a composition
        # (prepend/append/wrap) with no base layer to compose onto; that case
        # is handled per-command below (warn + skip), not by dropping names up
        # front.
        # Handle composition strategies: resolve composed content for non-replace commands
        resolver = PresetResolver(self.project_root)
        composed_dir = None
        commands_to_register = []
        for cmd in command_templates:
            strategy = cmd.get("strategy", "replace")
            if strategy != "replace":
                # Only pre-compose if this preset is the top composing layer.
                # If a higher-priority replace already wins, skip composition
                # here — reconciliation will write the correct content.
                layers = resolver.collect_all_layers(cmd["name"], "command")
                top_layer_is_ours = (
                    layers and layers[0]["path"].is_relative_to(preset_dir)
                )
                if top_layer_is_ours:
                    composed = resolver.resolve_content(cmd["name"], "command")
                    if composed is not None:
                        if composed_dir is None:
                            composed_dir = preset_dir / ".composed"
                            composed_dir.mkdir(parents=True, exist_ok=True)
                        composed_file = composed_dir / f"{cmd['name']}.md"
                        _write_text(composed_file, composed, encoding="utf-8")
                        commands_to_register.append({
                            **cmd,
                            "file": f".composed/{cmd['name']}.md",
                        })
                    else:
                        # No base layer to compose onto (e.g. the command it
                        # would wrap comes from an extension that isn't
                        # installed). Warn and skip this single command rather
                        # than aborting the whole install — mirrors the
                        # "composed is None" branch in
                        # _reconcile_composed_commands so command-mode and
                        # reconciliation behave identically.
                        import warnings
                        warnings.warn(
                            f"Command '{cmd['name']}' uses '{strategy}' "
                            f"strategy but no base command layer exists to "
                            f"compose onto; skipping. Provide a lower-priority "
                            f"preset, extension, or core command for it before "
                            f"using composition strategies.",
                            stacklevel=2,
                        )
                        continue
                else:
                    # Not the top layer — register raw file; reconciliation
                    # will overwrite with the correct composed/winning content.
                    # Note: CommandRegistrar may process frontmatter strategy: wrap
                    # from the raw file (legacy compat), but reconciliation runs
                    # immediately after install and corrects the final output.
                    commands_to_register.append(cmd)
            else:
                commands_to_register.append(cmd)

        try:
            registrar = self._command_registrar()
        except ImportError:
            return {}

        # Single-active rule (#2948): preset command overrides register for
        # the active integration only. A project without a recorded active
        # integration (init-options.json does not exist at all — a legacy
        # pre-init-options layout or direct library use) falls back to
        # detection-based registration for all agents. A recorded key with
        # no registrar config (e.g. "generic") naturally yields no matches
        # via only_agent instead of falling back.
        #
        # An init-options.json that exists but is corrupted, unreadable, or
        # has a malformed/empty "ai" value must not be treated the same as
        # "no file" — that would silently reintroduce all-agent
        # registration. Fail closed (register nothing) instead.
        resolved_agent = resolve_active_agent_for_registration(self.project_root)
        if resolved_agent is MISSING_INIT_OPTIONS_FILE:
            active_agent = None
        elif resolved_agent is None:
            return {}
        else:
            active_agent = resolved_agent
            # Mirror the extension path's ai_skills guard: when the active
            # agent is a command-backed integration (extension != "/SKILL.md")
            # running in skills mode, its preset command overrides render as
            # skills via _register_skills, not as command files. Command-mode
            # and skills-mode artifacts are mutually exclusive — writing both
            # (e.g. `integration use copilot` with `--skills`) leaves a stale
            # command file alongside the SKILL.md that is actually active.
            init_options = load_init_options(self.project_root)
            agent_config = registrar.AGENT_CONFIGS.get(active_agent)
            if (
                agent_config
                and is_ai_skills_enabled(init_options)
                and agent_config.get("extension") != "/SKILL.md"
            ):
                return {}

        return registrar.register_commands_for_all_agents(
            commands_to_register,
            manifest.id,
            preset_dir,
            self.project_root,
            create_missing_active_skills_dir=True,
            only_agent=active_agent,
            version=manifest.version,
        )

    def register_enabled_presets_for_agent(self, agent_name: str) -> None:
        """Re-register enabled presets' command overrides and skills for ``agent_name``.

        Mirrors ``ExtensionManager.register_enabled_extensions_for_agent`` for
        presets (#2948): ``integration use`` / ``switch`` call this for the
        newly active agent so a preset installed while a different
        integration was active gets rescaffolded on activation, instead of
        writing artifacts for inactive integrations at install time.
        ``_register_commands`` / ``_register_skills`` already resolve the
        active integration from init-options themselves, so this re-runs them
        for every enabled preset and merges the fresh result for
        ``agent_name`` into its stored registry metadata.

        Presets are processed in *reverse* priority order (lowest-precedence
        first). Each pass overwrites the same target command/skill files, so
        writing the highest-precedence preset last is what makes it win when
        two enabled presets override the same command — matching the
        priority stack documented for ``list_by_priority()``.
        """
        if not agent_name:
            return

        # Resolve once: whether agent_name is a command-backed integration
        # (extension != "/SKILL.md") currently running in skills mode, or
        # vice versa. Native skill-only agents (extension == "/SKILL.md",
        # e.g. claude/codex) have no command/skill toggle at all — both
        # registered_commands and registered_skills legitimately co-exist
        # for them by design, so this restriction only applies to
        # command-backed integrations.
        try:
            agent_config = self._command_registrar().AGENT_CONFIGS.get(agent_name)
        except ImportError:
            agent_config = None
        is_command_backed = bool(agent_config) and agent_config.get("extension") != "/SKILL.md"
        ai_skills_now = is_command_backed and is_ai_skills_enabled(
            load_init_options(self.project_root)
        )

        resolver = PresetResolver(self.project_root)
        affected_cmd_names: set = set()
        presets_by_priority = list(self.registry.list_by_priority())
        winning_pack_by_command: Dict[str, str] = {}
        winning_source_by_command: Dict[str, Path] = {}
        project_override_commands: set[str] = set()
        for candidate_pack_id, _candidate_metadata in presets_by_priority:
            candidate_manifest = resolver._get_manifest(
                self.presets_dir / candidate_pack_id
            )
            if candidate_manifest is None:
                continue
            for template in candidate_manifest.templates:
                command_name = template.get("name")
                if (
                    template.get("type") == "command"
                    and isinstance(command_name, str)
                ):
                    if (
                        resolver.overrides_dir / f"{command_name}.md"
                    ).is_file():
                        project_override_commands.add(command_name)
                    winning_pack_by_command.setdefault(
                        command_name, candidate_pack_id
                    )
                    source_file = template.get("file")
                    if isinstance(source_file, str):
                        winning_source_by_command.setdefault(
                            command_name,
                            self.presets_dir
                            / candidate_pack_id
                            / source_file,
                        )

        pending_command_cleanups: List[
            tuple[
                str,
                Dict[str, List[str]],
                List[str],
                Dict[str, str],
            ]
        ] = []
        successful_skill_replacements: set[tuple[str, str]] = set()
        pending_skill_cleanups: List[
            tuple[
                str,
                Path,
                Dict[str, List[str]],
                List[str],
                Dict[str, str],
            ]
        ] = []
        successful_command_replacements: set[tuple[str, str]] = set()
        for pack_id, metadata in reversed(presets_by_priority):
            pack_dir = self.presets_dir / pack_id
            manifest = resolver._get_manifest(pack_dir)
            if manifest is None:
                continue

            # Registration can write one command and then fail on a later
            # template. Record names first so final reconciliation can repair
            # any partial writes even when _register_commands never returns.
            for tmpl in manifest.templates:
                name = tmpl.get("name")
                if tmpl.get("type") == "command" and isinstance(name, str):
                    affected_cmd_names.add(name)

            # Isolate per-preset failures: one preset that fails to register
            # must not abort registration of the remaining enabled presets.
            try:
                registered_commands = self._register_commands(manifest, pack_dir)
                registered_command_names = set(
                    registered_commands.get(agent_name) or []
                )
                for tmpl in manifest.templates:
                    if tmpl.get("type") != "command":
                        continue
                    primary_name = tmpl.get("name")
                    if (
                        isinstance(primary_name, str)
                        and primary_name in registered_command_names
                    ):
                        successful_command_replacements.add(
                            (pack_id, primary_name)
                        )
                existing_commands = metadata.get("registered_commands", {})
                if not isinstance(existing_commands, dict):
                    existing_commands = {}
                merged_commands = copy.deepcopy(existing_commands)
                # Toggled command -> skills for this same agent:
                # _register_commands's ai_skills guard just made this a
                # no-op, but the command file this preset wrote while
                # command mode was active is still on disk and still
                # tracked. Do NOT unregister it yet — _register_skills()
                # below is an independently fallible replacement step, and
                # deleting the old artifact before it succeeds would leave
                # neither the old command file nor a new skill file if
                # skills registration raises. The old artifact is only
                # removed after the skills phase below completes without
                # raising, preserving command/skill mutual exclusion while
                # never leaving a transient failure with nothing in place
                # (#2948).
                stale_command_names: Optional[List[str]] = None
                if registered_commands.get(agent_name):
                    existing_names = merged_commands.get(agent_name, [])
                    merged_commands[agent_name] = existing_names + [
                        name
                        for name in registered_commands[agent_name]
                        if name not in existing_names
                    ]
                elif ai_skills_now and merged_commands.get(agent_name):
                    stale_command_names = merged_commands[agent_name]
                # Persist the commands phase immediately, mirroring
                # install_from_directory(): _register_skills is an
                # independently fallible phase, and if it raises, the files
                # the commands phase already wrote to disk must still be
                # tracked so preset removal can clean them up (#2948).
                if merged_commands != existing_commands:
                    self.registry.update(pack_id, {"registered_commands": merged_commands})

                registered_skills = self._register_skills(manifest, pack_dir)
                replaced_skill_names = set(registered_skills.get(agent_name) or [])
                for tmpl in manifest.templates:
                    if tmpl.get("type") != "command":
                        continue
                    primary_name = tmpl.get("name")
                    if not isinstance(primary_name, str):
                        continue
                    modern_name, legacy_name = self._skill_names_for_command(
                        primary_name
                    )
                    if (
                        modern_name in replaced_skill_names
                        or legacy_name in replaced_skill_names
                    ):
                        successful_skill_replacements.add(
                            (pack_id, primary_name)
                        )
                raw_existing_skills = metadata.get("registered_skills")
                if isinstance(raw_existing_skills, list) and raw_existing_skills:
                    # Legacy flat-list value: don't assume agent_name wrote
                    # every name (the first post-upgrade operation may be a
                    # direct switch to a different skill-mode agent) —
                    # infer real ownership from on-disk provenance instead
                    # (#2948).
                    existing_skills = self._infer_legacy_skill_provenance(
                        [n for n in raw_existing_skills if isinstance(n, str)],
                        pack_id,
                        fallback_agent=agent_name,
                    )
                else:
                    existing_skills = self._normalize_registered_skills(
                        raw_existing_skills, fallback_agent=agent_name
                    )
                merged_skills = copy.deepcopy(existing_skills)
                if registered_skills.get(agent_name):
                    existing_names = merged_skills.get(agent_name, [])
                    merged_skills[agent_name] = existing_names + [
                        name
                        for name in registered_skills[agent_name]
                        if name not in existing_names
                    ]
                elif is_command_backed and not ai_skills_now and merged_skills.get(agent_name):
                    # Mirror image: toggled skills -> command for this same
                    # agent. _get_skills_dir() no longer resolves a skills
                    # directory once ai_skills is off, so _register_skills
                    # is a no-op — but the SKILL.md this preset wrote while
                    # skills mode was active is still tracked and still on
                    # disk. Restore/remove it narrowly for this agent. This
                    # direction is already register-new-then-remove-old:
                    # _register_commands (the replacement) ran unconditionally
                    # above and only reaches here once it has already
                    # succeeded — but that call can still have returned
                    # empty or partial results (missing source template,
                    # safety-validation skip, corrupted manifest), so only
                    # retire the subset of stale skills whose corresponding
                    # command name was actually returned for this agent;
                    # anything unreplaced stays tracked and on disk (#2948).
                    stale_skill_names = merged_skills[agent_name]
                    skill_to_primary: Dict[str, str] = {}
                    for tmpl in manifest.templates:
                        if tmpl.get("type") != "command":
                            continue
                        primary_name = tmpl.get("name")
                        if not isinstance(primary_name, str):
                            continue
                        modern_name, legacy_name = self._skill_names_for_command(
                            primary_name
                        )
                        skill_to_primary[modern_name] = primary_name
                        skill_to_primary[legacy_name] = primary_name
                    pending_skill_cleanups.append(
                        (
                            pack_id,
                            pack_dir,
                            merged_skills,
                            stale_skill_names,
                            skill_to_primary,
                        )
                    )
                # A legacy flat-list registered_skills value (predating
                # per-agent provenance) must migrate to the dict format on
                # disk even when the rescaffolded names are unchanged from
                # what the list already held — comparing only the
                # *normalized* forms would otherwise treat that as a no-op
                # and leave the raw un-migrated list in the registry, which
                # later removal/switch handling treats as legacy
                # best-effort (restoring only the currently active agent's
                # directory) instead of per-agent provenance (#2948).
                needs_migration = (
                    isinstance(raw_existing_skills, list) and raw_existing_skills
                )
                if merged_skills != existing_skills or needs_migration:
                    self.registry.update(pack_id, {"registered_skills": merged_skills})

                # The skills phase above completed without raising, but a
                # non-raising result can still be empty or partial (missing
                # source template, safety-validation skip, corrupted
                # manifest) — retiring every stale command purely on "did
                # not raise" would delete a command whose replacement skill
                # never actually landed, leaving neither artifact. Only
                # retire the subset of stale commands whose corresponding
                # skill name was actually returned for this agent; anything
                # unreplaced stays tracked and on disk (#2948).
                if stale_command_names:
                    # Commands may carry aliases (CommandRegistrar.register_
                    # commands() tracks and returns primary + alias names
                    # flattened together into one list), but _register_
                    # skills() only ever renders/returns the *primary*
                    # command name's skill — running an alias's own name
                    # through _skill_names_for_command() never matches
                    # anything real, so an alias would stay tracked/on-disk
                    # forever even after its primary's skill replacement
                    # landed. Map each stale name back to its template's
                    # primary via the manifest so the whole primary+alias
                    # group is retired or kept together, based solely on
                    # whether the *primary*'s skill replacement actually
                    # landed (#2948).
                    alias_to_primary: Dict[str, str] = {}
                    for tmpl in manifest.templates:
                        if tmpl.get("type") != "command":
                            continue
                        primary_name = tmpl.get("name")
                        if not isinstance(primary_name, str):
                            continue
                        for alias in tmpl.get("aliases", []):
                            if isinstance(alias, str):
                                alias_to_primary[alias] = primary_name

                    pending_command_cleanups.append(
                        (
                            pack_id,
                            merged_commands,
                            stale_command_names,
                            alias_to_primary,
                        )
                    )
            except Exception as pack_err:
                from .. import _print_cli_warning

                _print_cli_warning(
                    "register preset artifacts for",
                    "preset",
                    pack_id,
                    pack_err,
                    continuing="Continuing with the remaining presets.",
                )
                continue

        # Registration writes each preset's raw layer. Reconcile before
        # retiring opposite-mode artifacts so project overrides and composed
        # winners are materialized first, and so cleanup runs last instead of
        # being undone by skill reconciliation.
        reconciled_commands: set[str] = set()
        reconciled_skills: set[str] = set()
        if affected_cmd_names:
            try:
                reconciled_commands = self._reconcile_composed_commands(
                    list(affected_cmd_names), target_agent=agent_name
                )
                reconciled_skills = self._reconcile_skills(
                    list(affected_cmd_names), target_agent=agent_name
                )
            except Exception as exc:
                import warnings

                warnings.warn(
                    f"Post-rescaffold reconciliation failed for '{agent_name}': "
                    f"{exc}. Agent command files may be stale; re-run "
                    f"'specify integration use {agent_name}' or reinstall "
                    f"affected presets to refresh.",
                    stacklevel=2,
                )

        successfully_replaced_winners = {
            command_name
            for command_name, winning_pack_id in winning_pack_by_command.items()
            if command_name not in project_override_commands
            and (
                (winning_pack_id, command_name)
                in successful_skill_replacements
                or (
                    command_name in reconciled_skills
                    and command_name in winning_source_by_command
                    and winning_source_by_command[command_name].is_file()
                )
            )
        }
        successfully_replaced_winners.update(
            project_override_commands & reconciled_skills
        )

        for (
            pack_id,
            merged_commands,
            stale_command_names,
            alias_to_primary,
        ) in pending_command_cleanups:
            fully_replaced = [
                command_name
                for command_name in stale_command_names
                if alias_to_primary.get(command_name, command_name)
                in successfully_replaced_winners
            ]
            if not fully_replaced:
                continue
            remaining_stale = [
                command_name
                for command_name in stale_command_names
                if command_name not in fully_replaced
            ]
            self._unregister_commands({agent_name: fully_replaced})
            if remaining_stale:
                merged_commands[agent_name] = remaining_stale
            else:
                merged_commands.pop(agent_name, None)
            self.registry.update(
                pack_id, {"registered_commands": merged_commands}
            )

        successfully_replaced_command_winners = {
            command_name
            for command_name, winning_pack_id in winning_pack_by_command.items()
            if command_name not in project_override_commands
            and (
                (winning_pack_id, command_name)
                in successful_command_replacements
                or (
                    command_name in reconciled_commands
                    and command_name in winning_source_by_command
                    and winning_source_by_command[command_name].is_file()
                )
            )
        }
        successfully_replaced_command_winners.update(
            project_override_commands & reconciled_commands
        )

        # Skill restoration walks the priority stack, so retire stale layers
        # from highest to lowest. The last cleanup then restores the true
        # non-preset fallback (or removes the skill) rather than cycling back
        # to a lower-priority preset.
        for (
            pack_id,
            pack_dir,
            merged_skills,
            stale_skill_names,
            skill_to_primary,
        ) in reversed(pending_skill_cleanups):
            fully_replaced = [
                skill_name
                for skill_name in stale_skill_names
                if skill_to_primary.get(skill_name)
                in successfully_replaced_command_winners
            ]
            if not fully_replaced:
                continue
            remaining_stale = [
                skill_name
                for skill_name in stale_skill_names
                if skill_name not in fully_replaced
            ]
            override_sources = {
                skill_name: f"override:{skill_to_primary[skill_name]}"
                for skill_name in fully_replaced
                if skill_name in skill_to_primary
            }
            self._unregister_skills(
                {agent_name: fully_replaced},
                pack_dir,
                additional_owned_sources=override_sources,
            )
            if remaining_stale:
                merged_skills[agent_name] = remaining_stale
            else:
                merged_skills.pop(agent_name, None)
            self.registry.update(
                pack_id, {"registered_skills": merged_skills}
            )

    def unregister_agent_artifacts(self, agent_name: str) -> None:
        """Remove ``agent_name``'s tracked preset command/skill artifacts.

        Mirrors ``ExtensionManager.unregister_agent_artifacts()`` (#2948):
        used by ``integration switch`` when deactivating the previous
        integration, so a preset's command overrides and skill mirrors
        written for that agent don't linger as orphans in its directory
        once a different (possibly not-yet-installed) integration becomes
        active — including custom preset commands and files the registrar
        would otherwise skip as user-modified.

        Scoped strictly to ``agent_name``: only that agent's own tracked
        artifacts and registry entries are touched. Other agents' files,
        tracking, and preset packs themselves are left untouched, and no
        priority-stack reconciliation runs — this is agent-scoped cleanup
        only, not preset removal.
        """
        if not agent_name:
            return

        try:
            registrar = self._command_registrar()
            agent_config = registrar.AGENT_CONFIGS.get(agent_name)
        except ImportError:
            registrar = None
            agent_config = None
        if agent_config is None or registrar is None:
            return

        for pack_id, metadata in list(self.registry.list().items()):
            updates: Dict[str, Any] = {}

            raw_skills = metadata.get("registered_skills", [])
            if isinstance(raw_skills, list) and raw_skills:
                # Legacy flat-list value predating per-agent provenance:
                # infer real ownership from on-disk markers before removing
                # anything, so only agent_name's actual share is unregistered
                # and the rest migrates to per-agent form instead of either
                # guessing every name belongs to agent_name or blindly
                # leaving other agents' shares unrecoverable (#2948).
                registered_skills_all = self._infer_legacy_skill_provenance(
                    [n for n in raw_skills if isinstance(n, str)],
                    pack_id,
                    fallback_agent=agent_name,
                )
                skills_migrated = True
            elif isinstance(raw_skills, dict):
                registered_skills_all = copy.deepcopy(raw_skills)
                skills_migrated = False
            else:
                registered_skills_all = {}
                skills_migrated = False

            registered_commands = metadata.get("registered_commands", {})
            if not isinstance(registered_commands, dict):
                registered_commands = {}

            agent_command_names = [
                n for n in registered_commands.get(agent_name, []) if isinstance(n, str)
            ]

            # Native SKILL.md agents (claude/codex/agy/…) materialize their
            # preset override in _register_commands(), tracked under
            # registered_commands, not registered_skills — see
            # _register_skills()'s own docstring ("Native skill agents …
            # materialize brand-new preset skills in _register_commands()").
            # A legacy flat-list registered_skills value predating that
            # split can still attribute the very same on-disk file to this
            # agent via provenance inference; unregistering through both
            # paths would double-process the identical directory (delete
            # via the commands path, then no-op "restore" via the skills
            # path since the directory is already gone). Mirror remove()'s
            # own coordination: whenever this agent's artifact is already
            # handled via registered_commands, never additionally treat it
            # as a registered_skills entry for the same agent.
            native_skills_entry_removed = False
            if agent_command_names and agent_config.get("extension") == "/SKILL.md":
                native_skills_entry_removed = agent_name in registered_skills_all
                registered_skills_all.pop(agent_name, None)

            if agent_command_names:
                command_names_to_unregister = agent_command_names
                if agent_config.get("extension") == "/SKILL.md":
                    agent_output = registrar._resolve_agent_dir(
                        agent_name, agent_config, self.project_root
                    )
                    shared_names: set[str] = set()
                    for other_agent, other_names in registered_commands.items():
                        if (
                            other_agent == agent_name
                            or not isinstance(other_names, list)
                        ):
                            continue
                        other_config = registrar.AGENT_CONFIGS.get(other_agent)
                        if (
                            not other_config
                            or other_config.get("extension") != "/SKILL.md"
                        ):
                            continue
                        other_output = registrar._resolve_agent_dir(
                            other_agent, other_config, self.project_root
                        )
                        if other_output == agent_output:
                            shared_names.update(
                                name
                                for name in other_names
                                if isinstance(name, str)
                            )
                    command_names_to_unregister = [
                        name
                        for name in agent_command_names
                        if name not in shared_names
                    ]
                if command_names_to_unregister:
                    self._unregister_commands(
                        {agent_name: command_names_to_unregister}
                    )
                new_registered_commands = copy.deepcopy(registered_commands)
                new_registered_commands.pop(agent_name, None)
                updates["registered_commands"] = new_registered_commands

            agent_skill_names = registered_skills_all.get(agent_name) or []
            if (
                agent_skill_names
                or skills_migrated
                or native_skills_entry_removed
            ):
                if agent_skill_names:
                    self._delete_agent_preset_skills(
                        agent_name, agent_skill_names, pack_id
                    )
                remaining = {
                    other_agent: names
                    for other_agent, names in registered_skills_all.items()
                    if other_agent != agent_name
                }
                updates["registered_skills"] = remaining

            if updates:
                self.registry.update(pack_id, updates)

    def _unregister_commands(self, registered_commands: Dict[str, List[str]]) -> None:
        """Remove previously registered command files from agent directories.

        Args:
            registered_commands: Dict mapping agent names to command name lists
        """
        try:
            registrar = self._command_registrar()
        except ImportError:
            return
        registrar.unregister_commands(registered_commands, self.project_root)

    def _merge_pack_registered_commands(
        self, pack_id: str, written: Optional[Dict[str, List[str]]]
    ) -> None:
        """Merge actually-written agent command registrations into a preset's metadata.

        Reconciliation (``_reconcile_composed_commands``) can write a
        preset's content into an agent directory the preset never wrote to
        before — most notably a historical (currently inactive) agent
        supplied via ``extra_agents`` when a higher-priority preset is
        removed. If that write isn't reflected back into the winning
        preset's own ``registered_commands``, the registry silently lies
        about which directories the preset owns: a later removal of this
        same preset only cleans up the agents it already knew about,
        orphaning the directory reconciliation just wrote to on its behalf
        (#2948).

        Args:
            pack_id: The preset whose metadata should be updated.
            written: ``{agent_name: [cmd_name, ...]}`` actually written by
                the reconciliation call just made, exactly mirroring
                ``CommandRegistrar.register_commands_for_non_skill_agents``'s
                return value. A falsy value is a no-op.
        """
        if not written:
            return
        metadata = self.registry.get(pack_id)
        if metadata is None:
            return  # pack_id no longer installed (e.g. removed mid-loop)
        existing_commands = metadata.get("registered_commands", {})
        if not isinstance(existing_commands, dict):
            existing_commands = {}
        merged_commands = copy.deepcopy(existing_commands)
        changed = False
        for agent_name, cmd_names in written.items():
            if not cmd_names:
                continue
            existing_names = merged_commands.get(agent_name, [])
            new_names = [n for n in cmd_names if n not in existing_names]
            if new_names:
                merged_commands[agent_name] = existing_names + new_names
                changed = True
        if changed:
            self.registry.update(pack_id, {"registered_commands": merged_commands})

    def _merge_extension_registered_commands(
        self, extension_id: str, written: Optional[Dict[str, List[str]]]
    ) -> None:
        """Merge reconciliation writes into an extension's registry entry."""
        if not written:
            return
        registry = ExtensionRegistry(self.project_root / ".specify" / "extensions")
        metadata = registry.get(extension_id)
        if metadata is None:
            return
        existing_commands = metadata.get("registered_commands", {})
        if not isinstance(existing_commands, dict):
            existing_commands = {}
        merged_commands = copy.deepcopy(existing_commands)
        changed = False
        for agent_name, cmd_names in written.items():
            existing_names = merged_commands.get(agent_name, [])
            new_names = [name for name in cmd_names if name not in existing_names]
            if new_names:
                merged_commands[agent_name] = existing_names + new_names
                changed = True
        if changed:
            registry.update(extension_id, {"registered_commands": merged_commands})

    def _reconcile_composed_commands(
        self,
        command_names: List[str],
        extra_agents: Optional[Set[str]] = None,
        target_agent: Optional[str] = None,
    ) -> Set[str]:
        """Re-resolve and re-register composed commands from the full stack.

        After install or remove, recompute the effective content for each
        command name that participates in composition, and write the winning
        content to the agent directories. This ensures command files always
        reflect the current priority stack rather than depending on
        install/remove order.

        Single-active rule (#2948): non-skill command-file registration
        performed by this pass is restricted to the active integration, the
        same as ``_register_commands``. Without this, reconciliation after
        install/remove would write command files for every detected
        non-skill agent even though registration itself is active-only,
        leaving inactive integrations with artifacts that are never
        recorded in ``registered_commands`` (and therefore never cleaned up
        on removal).

        Args:
            command_names: List of command names to reconcile
            extra_agents: Additional agent names to also reconcile besides
                the currently active one. Populated by ``remove()`` with the
                historical agents a just-removed preset's
                ``registered_commands`` actually targeted, so a surviving
                lower-priority preset's content is restored there too — not
                only for the currently active agent (#2948). Install/use
                callers omit this, preserving pure active-only behavior.
            target_agent: If set, report only command names written for this
                agent. Other callers receive the union of all written names.

        Returns:
            Command names successfully written by this reconciliation pass.
        """
        if not command_names:
            return set()

        # Every preset-owned command name flows through unchanged. Names are
        # NOT filtered by the ``speckit.<ns>.<cmd>`` shape: a self-contained
        # preset command scaffolds whether or not a like-named extension is
        # installed (parity with _register_commands), and a name whose base
        # layer has disappeared must still reach the loop below so its now
        # uncomposable stale file gets unregistered. The loop already skips
        # names that resolve to no layers at all (``if not layers: continue``).
        try:
            registrar = self._command_registrar()
        except ImportError:
            return set()

        resolver = PresetResolver(self.project_root)
        reconciled_commands: set[str] = set()

        def record_written(written: Dict[str, List[str]]) -> None:
            if target_agent is not None:
                reconciled_commands.update(written.get(target_agent, []))
            else:
                for names in written.values():
                    reconciled_commands.update(names)

        # Resolve the active-only restriction once. MISSING_INIT_OPTIONS_FILE
        # (legacy pre-init-options project) keeps the pre-#2948 fallback of
        # registering every detected non-skill agent; a corrupted/malformed
        # init-options.json fails closed via a sentinel that matches no real
        # agent name instead of silently falling back to "no restriction".
        resolved_agent = resolve_active_agent_for_registration(self.project_root)
        if resolved_agent is MISSING_INIT_OPTIONS_FILE:
            only_agent: Optional[str] = None
        elif resolved_agent is None:
            only_agent = ""
        else:
            only_agent = resolved_agent
            # Mirror _register_commands's ai_skills guard: a command-backed
            # active agent running in skills mode renders preset/extension
            # overrides as skills, not command files, so this non-skill
            # command reconciliation pass must not target it either.
            agent_config = registrar.AGENT_CONFIGS.get(only_agent)
            if (
                agent_config
                and is_ai_skills_enabled(load_init_options(self.project_root))
                and agent_config.get("extension") != "/SKILL.md"
            ):
                only_agent = ""

        # The active agent's participation is decided exclusively by the
        # only_agent guard above (which encodes the ai_skills mode). A
        # partially failed command→skills toggle can leave the active agent
        # behind in extra_agents via its stale registered_commands entry,
        # and register_commands_for_non_skill_agents admits every
        # extra_agents member even when only_agent excludes the agent —
        # recreating a command file for an agent now running in skills
        # mode. Never re-admit the active agent through the
        # historical-agents side channel (#2948).
        if extra_agents and isinstance(resolved_agent, str):
            extra_agents = set(extra_agents) - {resolved_agent}

        # Cache registry and manifests outside the loop to avoid
        # repeated filesystem reads for each command name.
        presets_by_priority = list(self.registry.list_by_priority())

        for cmd_name in command_names:
            layers = resolver.collect_all_layers(cmd_name, "command")
            if not layers:
                continue

            # If the top layer is replace, it wins entirely — lower layers
            # are irrelevant regardless of their strategies.
            top_is_replace = layers[0]["strategy"] == "replace"
            has_composition = not top_is_replace and any(
                layer["strategy"] != "replace" for layer in layers
            )
            if not has_composition:
                # Pure replace — the top layer wins.
                top_layer = layers[0]
                top_path = top_layer["path"]
                # Try to find which preset owns this layer
                registered = False
                for pack_id, _meta in presets_by_priority:
                    pack_dir = self.presets_dir / pack_id
                    if top_path.is_relative_to(pack_dir):
                        manifest = resolver._get_manifest(pack_dir)
                        if manifest:
                            for tmpl in manifest.templates:
                                if tmpl.get("name") == cmd_name and tmpl.get("type") == "command":
                                    written = self._register_for_non_skill_agents(
                                        registrar, [tmpl], manifest.id, pack_dir,
                                        only_agent=only_agent, extra_agents=extra_agents,
                                    )
                                    record_written(written)
                                    self._merge_pack_registered_commands(manifest.id, written)
                                    registered = True
                                    break
                        break
                if not registered:
                    # Top layer is a non-preset source (extension, core, or
                    # project override). Register directly from the layer path.
                    source = layers[0]["source"]
                    extension_id = None
                    written: Dict[str, List[str]] = {}
                    if source.startswith("extension:"):
                        # Use extension's own registration to preserve context formatting
                        extension_id = source.split(":", 1)[1].split(" ", 1)[0]
                        ext_dir = (
                            self.project_root / ".specify" / "extensions" / extension_id
                        )
                        ext_manifest_path = ext_dir / "extension.yml"
                        if ext_manifest_path.exists():
                            try:
                                from ..extensions import ExtensionManifest
                                ext_manifest = ExtensionManifest(ext_manifest_path)
                                # Filter to only the command being reconciled
                                matching_cmds = [
                                    c for c in ext_manifest.commands
                                    if c.get("name") == cmd_name
                                ]
                                if matching_cmds:
                                    written = registrar.register_commands_for_non_skill_agents(
                                        matching_cmds, extension_id, ext_dir,
                                        self.project_root,
                                        context_note=f"\n<!-- Extension: {extension_id} -->\n<!-- Config: .specify/extensions/{extension_id}/ -->\n",
                                        extension_id=extension_id,
                                        only_agent=only_agent,
                                        extra_agents=extra_agents,
                                    )
                                    record_written(written)
                                    registered = True
                            except (ImportError, FileNotFoundError, OSError):
                                # Extension registration failed; fall back to
                                # generic path-based registration below.
                                pass
                    if not registered:
                        source_id = extension_id or source
                        written = self._register_command_from_path(
                            registrar, cmd_name, top_path,
                            source_id=source_id,
                            only_agent=only_agent, extra_agents=extra_agents,
                        )
                        record_written(written)
                    if extension_id:
                        self._merge_extension_registered_commands(
                            extension_id, written
                        )
            else:
                # Composed command — resolve from full stack
                composed = resolver.resolve_content(cmd_name, "command")
                if composed is None:
                    # Composition no longer possible (e.g. base layer removed).
                    # Unregister any stale command file from non-skill agents.
                    import warnings
                    warnings.warn(
                        f"Cannot compose command '{cmd_name}': no base layer. "
                        f"Stale command files may remain.",
                        stacklevel=2,
                    )
                    registrar._ensure_configs()
                    # Include aliases from the top layer's manifest
                    cmd_names_to_unregister = [cmd_name]
                    for _pid, _meta in presets_by_priority:
                        _pd = self.presets_dir / _pid
                        _m = resolver._get_manifest(_pd)
                        if _m:
                            for _t in _m.templates:
                                if _t.get("name") == cmd_name and _t.get("type") == "command":
                                    for alias in _t.get("aliases", []):
                                        if isinstance(alias, str):
                                            cmd_names_to_unregister.append(alias)
                                    break
                    # Mirror the active-only restriction used elsewhere in
                    # this pass: without it, unregistering a stale composed
                    # command would touch every non-skill agent's directory,
                    # deleting historical artifacts from integrations that
                    # were never active when this preset registered (#2948).
                    registrar.unregister_commands(
                        {
                            agent: cmd_names_to_unregister
                            for agent in registrar.AGENT_CONFIGS
                            if registrar.AGENT_CONFIGS[agent].get("extension") != "/SKILL.md"
                            and (
                                only_agent is None
                                or agent == only_agent
                                or agent in (extra_agents or ())
                            )
                        },
                        self.project_root,
                    )
                    continue

                # Write to the highest-priority preset's .composed dir
                registered = False
                for pack_id, _meta in presets_by_priority:
                    pack_dir = self.presets_dir / pack_id
                    manifest = resolver._get_manifest(pack_dir)
                    if not manifest:
                        continue
                    for tmpl in manifest.templates:
                        if tmpl.get("name") == cmd_name and tmpl.get("type") == "command":
                            composed_dir = pack_dir / ".composed"
                            composed_dir.mkdir(parents=True, exist_ok=True)
                            composed_file = composed_dir / f"{cmd_name}.md"
                            _write_text(composed_file, composed, encoding="utf-8")
                            written = self._register_for_non_skill_agents(
                                registrar,
                                [{**tmpl, "file": f".composed/{cmd_name}.md"}],
                                manifest.id, pack_dir,
                                only_agent=only_agent, extra_agents=extra_agents,
                            )
                            record_written(written)
                            self._merge_pack_registered_commands(manifest.id, written)
                            registered = True
                            break
                    else:
                        continue
                    break
                if not registered:
                    # No preset owns this composed command — write to a
                    # shared .composed dir and register from the top layer.
                    shared_composed = self.presets_dir / ".composed"
                    shared_composed.mkdir(parents=True, exist_ok=True)
                    composed_file = shared_composed / f"{cmd_name}.md"
                    _write_text(composed_file, composed, encoding="utf-8")
                    source = layers[0]["source"]
                    if source.startswith("extension:"):
                        source_id = source.split(":", 1)[1].split(" ", 1)[0]
                    else:
                        source_id = source
                    written = self._register_command_from_path(
                        registrar, cmd_name, composed_file,
                        source_id=source_id,
                        only_agent=only_agent, extra_agents=extra_agents,
                    )
                    record_written(written)
                    if source.startswith("extension:"):
                        self._merge_extension_registered_commands(
                            source_id, written
                        )

        return reconciled_commands

    def _register_command_from_path(
        self,
        registrar: Any,
        cmd_name: str,
        cmd_path: Path,
        source_id: str = "reconciled",
        only_agent: Optional[str] = None,
        extra_agents: Optional[Set[str]] = None,
    ) -> Dict[str, List[str]]:
        """Register a single command from a file path (non-preset source).

        Used by reconciliation when the winning layer is an extension,
        core template, or project override rather than a preset.

        Args:
            registrar: CommandRegistrar instance
            cmd_name: Command name
            cmd_path: Path to the command file
            source_id: Source attribution for rendered output
            only_agent: If set, restrict registration to this single agent (#2948).
            extra_agents: Additional agent names to register for besides
                ``only_agent`` (post-removal reconciliation only, #2948).

        Returns:
            ``{agent_name: [cmd_name, ...]}`` for every agent this call
            actually registered the command for (empty if the source path
            doesn't exist or nothing was written).
        """
        if not cmd_path.exists():
            return {}
        cmd_tmpl: Dict[str, Any] = {
            "name": cmd_name,
            "type": "command",
            "file": cmd_path.name,
        }
        # Load aliases from extension manifest when the winning layer is an extension
        if source_id and not source_id.startswith("preset:"):
            try:
                from ..extensions import ExtensionManifest
                for ext_dir in (self.project_root / ".specify" / "extensions").iterdir():
                    if not ext_dir.is_dir():
                        continue
                    if cmd_path.is_relative_to(ext_dir):
                        manifest_path = ext_dir / "extension.yml"
                        if manifest_path.exists():
                            ext_manifest = ExtensionManifest(manifest_path)
                            for cmd in ext_manifest.commands:
                                if cmd.get("name") == cmd_name:
                                    aliases = cmd.get("aliases", [])
                                    if isinstance(aliases, list) and aliases:
                                        cmd_tmpl["aliases"] = aliases
                                    break
                        break
            except Exception:
                pass  # best-effort alias loading
        return self._register_for_non_skill_agents(
            registrar, [cmd_tmpl], source_id, cmd_path.parent,
            only_agent=only_agent, extra_agents=extra_agents,
        )

    def _register_for_non_skill_agents(
        self,
        registrar: Any,
        commands: List[Dict[str, Any]],
        source_id: str,
        source_dir: Path,
        only_agent: Optional[str] = None,
        extra_agents: Optional[Set[str]] = None,
    ) -> Dict[str, List[str]]:
        """Register commands for non-skill agents during reconciliation.

        Skill-based agents (``/SKILL.md`` layout) are handled separately:
        - On removal: ``_unregister_skills()`` restores from core/extension,
          then ``_reconcile_skills()`` re-runs ``_register_skills()`` for the
          next winning preset so SKILL.md files get proper frontmatter and
          descriptions.
        - On install: ``_register_skills()`` writes formatted SKILL.md, then
          ``_reconcile_skills()`` ensures the actual priority winner is used.

        Writing raw command content to skill agents would produce invalid
        SKILL.md files (missing skill frontmatter, descriptions, etc.).

        Args:
            only_agent: If set, restrict registration to this single agent,
                matching the active-only rule applied by ``_register_commands``
                (#2948).
            extra_agents: Additional agent names to register for besides
                ``only_agent``. Used by post-removal reconciliation to also
                restore surviving content into historical agent directories
                a just-removed preset actually wrote to (#2948).

        Returns:
            ``{agent_name: [cmd_name, ...]}`` for every agent this call
            actually registered a command for, mirroring
            ``CommandRegistrar.register_commands_for_non_skill_agents``'s
            return value so callers can merge it into a preset's own
            ``registered_commands`` tracking (#2948).
        """
        return registrar.register_commands_for_non_skill_agents(
            commands, source_id, source_dir, self.project_root,
            only_agent=only_agent, extra_agents=extra_agents,
        )


===== ARQUIVO: src/specify_cli/presets/_manager_skills.py =====
"""Agent skill registration and safe reconciliation for installed presets."""

import copy
import os
from pathlib import Path
from typing import TYPE_CHECKING, Any, Dict, List, Optional, Set, Union

if TYPE_CHECKING:
    from ..agents import CommandRegistrar


from .._init_options import is_ai_skills_enabled
from .._invocation_style import get_invocation_prefix
from .._utils import dump_frontmatter
from ..file_helper import FileHelper
from ..integrations._file_changes import unlink_in_directory
from ..integrations.base import IntegrationBase
from ..integrations._registration import project_registration
from ._manager_commands import _substitute_core_template
from ._manifest import PresetManifest, PresetValidationError
from ._resolver import PresetResolver


class _PresetSkillMethods:
    """Skill artifact methods shared through PresetManager's lifecycle state."""

    class _FilteredManifest:
        """Wrapper that exposes only selected command templates from a manifest.

        Used by _reconcile_skills to avoid overwriting skills for commands
        that aren't being reconciled.
        """

        def __init__(self, manifest: "PresetManifest", cmd_names: set):
            self._manifest = manifest
            self._cmd_names = cmd_names

        def __getattr__(self, name: str):
            return getattr(self._manifest, name)

        @property
        def templates(self) -> List[Dict[str, Any]]:
            return [
                t for t in self._manifest.templates
                if t.get("name") in self._cmd_names
            ]

    def _merge_pack_registered_skills(
        self, pack_id: str, written: Optional[Dict[str, List[str]]]
    ) -> None:
        """Merge actually-written agent skill registrations into a preset's metadata.

        Mirrors :meth:`_merge_pack_registered_commands` for the skills
        side: ``_reconcile_skills`` can render a preset's SKILL.md content
        into an agent directory the preset never wrote to before — most
        notably a historical (currently inactive) agent restored via
        ``extra_skills_dirs`` when a higher-priority preset is removed. If
        that write isn't reflected back into the winning preset's own
        ``registered_skills``, a later removal of this same preset only
        cleans up the agents it already knew about, orphaning the skill
        directory reconciliation just wrote to on its behalf (#2948).

        Args:
            pack_id: The preset whose metadata should be updated.
            written: ``{agent_name: [skill_name, ...]}`` actually written
                by the ``_register_skills`` call just made. A falsy value
                is a no-op.
        """
        if not written:
            return
        metadata = self.registry.get(pack_id)
        if metadata is None:
            return  # pack_id no longer installed (e.g. removed mid-loop)
        raw_existing_skills = metadata.get("registered_skills")
        if isinstance(raw_existing_skills, list) and raw_existing_skills:
            # Legacy flat-list value: infer real per-agent ownership from
            # on-disk provenance rather than guessing (#2948).
            fallback_agent = next(iter(written)) if written else None
            existing_skills = self._infer_legacy_skill_provenance(
                [n for n in raw_existing_skills if isinstance(n, str)],
                pack_id,
                fallback_agent=fallback_agent,
            )
        else:
            existing_skills = self._normalize_registered_skills(raw_existing_skills)
        merged_skills = copy.deepcopy(existing_skills)
        changed = (
            isinstance(raw_existing_skills, list) and bool(raw_existing_skills)
        )
        for agent_name, skill_names in written.items():
            if not skill_names:
                continue
            existing_names = merged_skills.get(agent_name, [])
            new_names = [n for n in skill_names if n not in existing_names]
            if new_names:
                merged_skills[agent_name] = existing_names + new_names
                changed = True
        if changed:
            self.registry.update(pack_id, {"registered_skills": merged_skills})

    @project_registration
    def _reconcile_skills(
        self,
        command_names: List[str],
        extra_skills_dirs: Optional[
            Dict[Path, tuple[Optional[str], List[str]]]
        ] = None,
        target_agent: Optional[str] = None,
    ) -> Set[str]:
        """Re-register skills for commands whose winning layer changed.

        After a preset is removed, finds the next preset in the priority
        stack that provides each command and re-runs skill registration
        for that preset so SKILL.md files reflect the current winner.

        Args:
            command_names: List of command names to reconcile skills for
            extra_skills_dirs: Additional
                ``{skills_dir: (renderer_agent, managed_skill_names)}``
                entries restored by ``_unregister_skills``. Reconciliation
                is limited to the names actually managed in each directory.
            target_agent: If set, report only command names written for this
                agent. Other callers receive the union of all written names.

        Returns:
            Command names whose skill output was successfully written.
        """
        if not command_names:
            return set()

        # Preset-owned command names are not filtered by the
        # ``speckit.<ns>.<cmd>`` shape here either: a self-contained preset
        # command renders its skill whether or not a like-named extension is
        # installed. The per-name loop below skips anything that doesn't
        # resolve to a managed skill directory.
        resolver = PresetResolver(self.project_root)
        active_skills_dir = self._get_skills_dir()

        from .. import load_init_options

        init_opts = load_init_options(self.project_root)
        active_ai = init_opts.get("ai") if isinstance(init_opts, dict) else None
        if not isinstance(active_ai, str) or not active_ai:
            active_ai = None

        # Cache registry once to avoid repeated filesystem reads
        presets_by_priority = list(self.registry.list_by_priority())

        # Group command names by winning preset to batch _register_skills calls
        # while only registering skills for the specific commands being
        # reconciled. This resolution (which preset/content wins) is
        # directory-independent, so it's computed once and then applied to
        # every affected directory below.
        preset_cmds: Dict[str, List[str]] = {}
        composed_winners: Dict[str, str] = {}
        # Composing winners whose stack no longer has a replace base:
        # their .composed cache and skill are stale.
        unresolved_winners: Dict[str, str] = {}
        non_preset_skills: List[tuple] = []
        managed_skill_names: set = set()
        reconciled_skill_commands: set[str] = set()

        for cmd_name in command_names:
            layers = resolver.collect_all_layers(cmd_name, "command")
            if not layers:
                continue

            skill_name, legacy_skill_name = self._skill_names_for_command(
                cmd_name
            )
            candidate_skill_names = {skill_name, legacy_skill_name}
            # Track whether any preset previously registered this skill
            # (i.e., it was actively managed), so a not-yet-existing skill
            # dir can be re-created per affected directory below.
            for _pid, meta in presets_by_priority:
                if not isinstance(meta, dict):
                    continue
                recorded = meta.get("registered_skills", [])
                if isinstance(recorded, dict):
                    recorded_names = {
                        name
                        for names in recorded.values()
                        if isinstance(names, list)
                        for name in names
                    }
                elif isinstance(recorded, list):
                    recorded_names = set(recorded)
                else:
                    recorded_names = set()
                recorded_candidates = (
                    candidate_skill_names & recorded_names
                )
                if recorded_candidates:
                    managed_skill_names.update(recorded_candidates)

            top_path = layers[0]["path"]
            # Find the preset that owns the winning layer
            found_preset = False
            for pack_id, _meta in presets_by_priority:
                pack_dir = self.presets_dir / pack_id
                if top_path.is_relative_to(pack_dir):
                    if layers[0]["strategy"] != "replace":
                        if resolver.resolve_content(cmd_name, "command") is None:
                            if not any(
                                layer["strategy"] == "replace"
                                for layer in layers
                            ):
                                # Nothing left to compose onto: drop stale
                                # caches across the baseless stack so none can
                                # be rendered back into a skill.
                                unresolved_winners[cmd_name] = pack_id
                                for layer_pack_id, _layer_meta in presets_by_priority:
                                    if not PresetResolver._is_safe_registry_id(
                                        layer_pack_id
                                    ):
                                        continue
                                    layer_pack_dir = self.presets_dir / layer_pack_id
                                    if any(
                                        layer["path"].is_relative_to(layer_pack_dir)
                                        for layer in layers
                                    ):
                                        unlink_in_directory(
                                            layer_pack_dir / ".composed" / f"{cmd_name}.md",
                                            root=self.project_root,
                                        )
                            else:
                                # A replace base still exists, so a surviving
                                # layer could not be read or decoded: keep the
                                # cache and render the skill from it, as a
                                # rescaffold does.
                                preset_cmds.setdefault(pack_id, []).append(cmd_name)
                        else:
                            preset_cmds.setdefault(pack_id, []).append(cmd_name)
                            composed_winners[cmd_name] = pack_id
                    else:
                        preset_cmds.setdefault(pack_id, []).append(cmd_name)
                    found_preset = True
                    break
            if not found_preset:
                # Winner is a non-preset source (core/extension/override).
                # Track the winning layer path for skill restoration.
                non_preset_skills.append((skill_name, cmd_name, layers[0]))

        core_ext_skills = [s for s in non_preset_skills if s[2]["source"] != "project override"]
        override_skills = [s for s in non_preset_skills if s[2]["source"] == "project override"]

        def apply_to_dir(
            skills_dir: Path,
            dir_agent: Optional[str],
            *,
            is_active: bool,
            managed_names: Optional[Set[str]] = None,
        ) -> None:
            dir_managed_names = (
                managed_skill_names if managed_names is None else managed_names
            )
            # Restore skills for commands whose winner is non-preset.
            # _unregister_skills_in_dir can remove the skill file, so
            # overrides must be handled directly (create dir + write)
            # without that call.
            dir_core_ext_names = [
                candidate
                for _skill_name, cmd_name, _top_layer in core_ext_skills
                for candidate in self._skill_names_for_command(cmd_name)
                if candidate in dir_managed_names
            ]
            if dir_core_ext_names:
                self._unregister_skills_in_dir(
                    dir_core_ext_names,
                    skills_dir,
                    dir_agent,
                    restore_from_bundled_core=True,
                )

            for _skill_name, cmd_name, top_layer in override_skills:
                target_skill_names = [
                    name
                    for name in self._skill_names_for_command(cmd_name)
                    if name in dir_managed_names
                ]
                if not target_skill_names:
                    continue
                try:
                    from .. import SKILL_DESCRIPTIONS
                    from ..shared_infra import _write_shared_text
                    registrar = self._command_registrar()
                    content = top_layer["path"].read_text(encoding="utf-8")
                    fm, body = registrar.parse_frontmatter(content)
                    short_name = cmd_name
                    if short_name.startswith("speckit."):
                        short_name = short_name[len("speckit."):]
                    desc = fm.get("description", "") or SKILL_DESCRIPTIONS.get(
                        short_name.replace(".", "-"),
                        f"Command: {short_name}",
                    )
                    selected_ai = dir_agent if isinstance(dir_agent, str) else ""
                    if selected_ai:
                        body = registrar.resolve_skill_placeholders(
                            selected_ai, fm, body, self.project_root
                        )
                        body = self._resolve_skill_command_refs(
                            body, registrar, selected_ai, self.project_root
                        )
                    from ..integrations import get_integration
                    integration = get_integration(selected_ai) if selected_ai else None
                    skill_title = self._skill_title_from_command(cmd_name)
                    wrote_override = False
                    for target_skill_name in target_skill_names:
                        skill_subdir = skills_dir / target_skill_name
                        # Same symlink guard as _register_skills's
                        # registration path (#2948).
                        if not self._validate_skill_subdir(
                            skill_subdir,
                            create=True,
                            skills_root=skills_dir,
                        ):
                            continue
                        fm_data = registrar.build_skill_frontmatter(
                            selected_ai,
                            target_skill_name,
                            desc,
                            f"override:{cmd_name}",
                        )
                        registrar.apply_argument_hint(
                            fm, fm_data, integration
                        )
                        fm_text = dump_frontmatter(fm_data)
                        skill_content = (
                            f"---\n{fm_text}\n---\n\n"
                            f"# Speckit {skill_title} Skill\n\n{body}\n"
                        )
                        if integration is not None and hasattr(
                            integration, "post_process_skill_content"
                        ):
                            skill_content = (
                                integration.post_process_skill_content(
                                    skill_content
                                )
                            )
                        _write_shared_text(
                            skills_dir,
                            skill_subdir / "SKILL.md",
                            skill_content,
                        )
                        wrote_override = True
                    if (
                        wrote_override
                        and (
                            target_agent is None
                            or dir_agent == target_agent
                        )
                    ):
                        reconciled_skill_commands.add(cmd_name)
                except Exception:
                    pass  # best-effort override skill restoration

            # Register skills only for the specific commands being
            # reconciled, not all commands in each winning preset's
            # manifest.
            for pack_id, cmds in preset_cmds.items():
                dir_cmds = [
                    cmd
                    for cmd in cmds
                    if any(
                        name in dir_managed_names
                        for name in self._skill_names_for_command(cmd)
                    )
                ]
                if not dir_cmds:
                    continue
                pack_dir = self.presets_dir / pack_id
                manifest_path = pack_dir / "preset.yml"
                if not manifest_path.exists():
                    continue
                try:
                    manifest = PresetManifest(manifest_path)
                except PresetValidationError:
                    continue
                cmds_set = set(dir_cmds)
                filtered_manifest = self._FilteredManifest(manifest, cmds_set)
                # Not dead code: _register_skills only *overwrites* skill
                # subdirectories that already exist (plus brand-new ones for
                # the active ai_skills agent). For a restore into a
                # historical directory, _unregister_skills has just deleted
                # the retiring preset's subdirectory, so pre-create the
                # tracked (dir_managed_names) subdirectories here — under
                # the same symlink guard — or the surviving preset's
                # override would be silently skipped (#2948).
                for cmd_name in dir_cmds:
                    for skill_name in self._skill_names_for_command(cmd_name):
                        if skill_name not in dir_managed_names:
                            continue
                        skill_subdir = skills_dir / skill_name
                        if not self._validate_skill_subdir(
                            skill_subdir,
                            create=True,
                            skills_root=skills_dir,
                        ):
                            continue
                if is_active:
                    # Preserve exact prior behaviour for the currently
                    # active directory (including the ability to create
                    # brand-new skill subdirectories when ai_skills is on).
                    # On removal, write only the skill names this directory
                    # may manage, so a user-owned modern/legacy sibling of a
                    # recomposed skill is left alone.
                    written = self._register_skills(
                        filtered_manifest, pack_dir, only_skill_names=managed_names,
                    )
                else:
                    written = self._register_skills(
                        filtered_manifest, pack_dir,
                        target_dir=skills_dir, target_agent=dir_agent or "",
                    )
                if target_agent is None:
                    written_names = {
                        name
                        for names in written.values()
                        for name in names
                    }
                else:
                    written_names = set(written.get(target_agent, []))
                for cmd_name in dir_cmds:
                    if written_names.intersection(
                        self._skill_names_for_command(cmd_name)
                    ):
                        reconciled_skill_commands.add(cmd_name)
                # The winning preset may not have previously written to
                # this directory's agent (most notably a historical agent
                # reconciliation just restored content into via
                # extra_skills_dirs). If that write isn't merged back into
                # the preset's own registered_skills, its registry entry
                # silently lies about which directories it owns and a
                # later removal of this same preset orphans the directory
                # reconciliation just wrote to on its behalf (#2948).
                self._merge_pack_registered_skills(pack_id, written)

        extra_dirs = extra_skills_dirs or {}
        if active_skills_dir:
            active_provenance = extra_dirs.get(active_skills_dir)
            active_names: Optional[Set[str]] = None
            if extra_skills_dirs is not None:
                # Removal restores only skills the removed preset still owned,
                # but a surviving preset composing over a removed lower layer
                # owns its skill: recompose it while it keeps that marker.
                active_names = set(active_provenance[1]) if active_provenance else set()
                active_names |= self._skills_owned_by_preset(
                    active_skills_dir, composed_winners
                )
                # Command-file agents unregister an uncomposable command;
                # retire its skill too while it still carries the marker.
                for stale_skill in self._skills_owned_by_preset(
                    active_skills_dir, unresolved_winners
                ):
                    stale_dir = active_skills_dir / stale_skill
                    if self._validate_skill_subdir(
                        stale_dir, create=False, skills_root=active_skills_dir
                    ):
                        # Only the generated file: anything else the user
                        # keeps in the directory stays.
                        unlink_in_directory(
                            stale_dir / "SKILL.md",
                            root=(
                                self.project_root
                                if stale_dir.is_relative_to(self.project_root)
                                else active_skills_dir
                            ),
                        )
            if active_names is None or active_names:
                apply_to_dir(
                    active_skills_dir,
                    active_ai,
                    is_active=True,
                    managed_names=active_names,
                )

        for extra_dir, (extra_agent, extra_names) in extra_dirs.items():
            if extra_dir == active_skills_dir:
                continue  # already reconciled above as the active directory
            apply_to_dir(
                extra_dir,
                extra_agent,
                is_active=False,
                managed_names=set(extra_names),
            )

        return reconciled_skill_commands

    def _skills_owned_by_preset(
        self, skills_dir: Path, owners: Dict[str, str]
    ) -> Set[str]:
        """Return skills in ``skills_dir`` whose source marker names their preset.

        ``owners`` maps command names to the expected owning preset id.
        """
        registrar = self._command_registrar()
        owned: Set[str] = set()
        for cmd_name, pack_id in owners.items():
            for skill_name in self._skill_names_for_command(cmd_name):
                if not self._validate_skill_subdir(
                    skills_dir / skill_name, create=False, skills_root=skills_dir
                ):
                    continue
                try:
                    # Named from the helper's root, which may be relative.
                    with FileHelper(skills_dir) as files:
                        content = files.read_text(Path(skill_name) / "SKILL.md")
                except (OSError, ValueError):
                    # Missing, unreadable, not a regular file or not UTF-8.
                    continue
                metadata = registrar.parse_frontmatter(content)[0].get("metadata")
                if isinstance(metadata, dict) and metadata.get("source") == f"preset:{pack_id}":
                    owned.add(skill_name)
        return owned

    def _resolve_agent_skills_dir(self, agent_name: str) -> Path:
        """Resolve the real skill output directory for an integration."""
        from .. import _get_skills_dir as _project_skills_dir

        registrar = self._command_registrar()
        agent_config = registrar.AGENT_CONFIGS.get(agent_name)
        if agent_config and agent_config.get("extension") == "/SKILL.md":
            return registrar._resolve_agent_dir(
                agent_name, agent_config, self.project_root
            )
        return _project_skills_dir(self.project_root, agent_name)

    def _skills_validation_root(self, skills_dir: Path) -> Optional[Path]:
        """Return the trusted root containing a project or user skill dir."""
        for root in (self.project_root, Path.home()):
            if skills_dir.is_relative_to(root):
                return root
        return None

    @project_registration
    def _get_skills_dir(self) -> Optional[Path]:
        """Return the active skills directory for preset skill overrides.

        Uses :func:`resolve_active_skills_dir` for activation/detection,
        then resolves native skill agents through the registrar's output
        directory so integrations such as Hermes write to their global
        skills path rather than their project-local detection marker.

        Returns ``None`` (instead of raising) when the directory cannot
        be created due to symlink, containment, or permission issues so
        that callers can fall back gracefully.
        """
        from .. import (
            _print_cli_warning,
            load_init_options,
            resolve_active_skills_dir,
        )
        from ..shared_infra import _ensure_safe_shared_directory
        opts = load_init_options(self.project_root)
        if isinstance(opts, dict) and opts.get("ai") == "generic":
            return None
        try:
            skills_dir = resolve_active_skills_dir(self.project_root)
        except (ValueError, OSError) as exc:
            _print_cli_warning(
                "resolve", "skills directory", None, exc,
                continuing="Continuing without skill registration.",
            )
            return None
        if skills_dir is None:
            return None

        selected_ai = opts.get("ai") if isinstance(opts, dict) else None
        if not isinstance(selected_ai, str) or not selected_ai:
            return skills_dir

        agent_skills_dir = self._resolve_agent_skills_dir(selected_ai)
        if agent_skills_dir == skills_dir:
            return skills_dir

        validation_root = self._skills_validation_root(agent_skills_dir)
        if validation_root is None:
            _print_cli_warning(
                "resolve",
                "skills directory",
                str(agent_skills_dir),
                ValueError("skills directory is outside trusted roots"),
                continuing="Continuing without skill registration.",
            )
            return None
        try:
            _ensure_safe_shared_directory(
                validation_root,
                agent_skills_dir,
                context="preset skills directory",
            )
        except (ValueError, OSError) as exc:
            _print_cli_warning(
                "resolve", "skills directory", str(agent_skills_dir), exc,
                continuing="Continuing without skill registration.",
            )
            return None
        return agent_skills_dir

    @staticmethod
    def _skill_names_for_command(cmd_name: str) -> tuple[str, str]:
        """Return the modern and legacy skill directory names for a command."""
        raw_short_name = cmd_name
        if raw_short_name.startswith("speckit."):
            raw_short_name = raw_short_name[len("speckit."):]

        modern_skill_name = f"speckit-{raw_short_name.replace('.', '-')}"
        legacy_skill_name = f"speckit.{raw_short_name}"
        return modern_skill_name, legacy_skill_name

    @staticmethod
    def _skill_title_from_command(cmd_name: str) -> str:
        """Return a human-friendly title for a skill command name."""
        title_name = cmd_name
        if title_name.startswith("speckit."):
            title_name = title_name[len("speckit."):]
        return title_name.replace(".", " ").replace("-", " ").title()

    @staticmethod
    def _resolve_skill_command_refs(
        body: str,
        registrar: "CommandRegistrar",
        selected_ai: str,
        project_root: "Path | None" = None,
    ) -> str:
        """Render ``__SPECKIT_COMMAND_*__`` tokens in a skill body as invocations.

        Looks up the agent's invoke separator and rewrites each
        ``__SPECKIT_COMMAND_<NAME>__`` placeholder into the matching
        agent-native invocation -- ``/speckit-<cmd>`` or ``$speckit-<cmd>`` for
        a ``-`` separator, ``/speckit.<cmd>`` for ``.``, or
        ``/skill:speckit-<cmd>`` for skill-colon agents (e.g. Kimi) -- the
        same rendering the command layer applies via
        ``CommandRegistrar.register_commands()``.

        For dual-layout agents (e.g. Bob) the separator depends on the
        project's persisted skills state, so -- when *project_root* is provided
        -- the separator is resolved from the integration via
        ``invoke_separator_for_mode`` rather than the single static
        ``AGENT_CONFIGS`` value.
        """
        separator = None
        if project_root is not None and isinstance(selected_ai, str):
            try:
                from .. import load_init_options
                from ..integrations import get_integration

                integration = get_integration(selected_ai)
                if integration is not None:
                    separator = integration.invoke_separator_for_mode(
                        is_ai_skills_enabled(load_init_options(project_root))
                    )
            except Exception:
                separator = None
        if separator is None:
            separator = registrar.AGENT_CONFIGS.get(selected_ai, {}).get(
                "invoke_separator", "."
            )
        prefix = get_invocation_prefix(selected_ai, separator == "-")
        return IntegrationBase.resolve_command_refs(body, separator, prefix)

    def _build_extension_skill_restore_index(self) -> Dict[str, Dict[str, Any]]:
        """Index extension-backed skill restore data by skill directory name."""
        from ..extensions import ExtensionManifest, ValidationError

        resolver = PresetResolver(self.project_root)
        extensions_dir = self.project_root / ".specify" / "extensions"
        restore_index: Dict[str, Dict[str, Any]] = {}

        for _priority, ext_id, _metadata in resolver._get_all_extensions_by_priority():
            ext_dir = extensions_dir / ext_id
            manifest_path = ext_dir / "extension.yml"
            if not manifest_path.is_file():
                continue

            try:
                manifest = ExtensionManifest(manifest_path)
            except (ValidationError, TypeError, AttributeError):
                continue

            ext_root = ext_dir.resolve()
            for cmd_info in manifest.commands:
                cmd_name = cmd_info.get("name")
                cmd_file_rel = cmd_info.get("file")
                if not isinstance(cmd_name, str) or not isinstance(cmd_file_rel, str):
                    continue

                cmd_path = Path(cmd_file_rel)
                if cmd_path.is_absolute():
                    continue

                try:
                    source_file = (ext_root / cmd_path).resolve()
                    source_file.relative_to(ext_root)
                except (OSError, ValueError):
                    continue

                if not source_file.is_file():
                    continue

                restore_info = {
                    "command_name": cmd_name,
                    "source_file": source_file,
                    "source": f"extension:{manifest.id}",
                    "author": manifest.data["extension"].get("author"),
                    "version": manifest.version,
                    "extension_id": manifest.id,
                    "extension_dir": ext_root,
                    "resources": cmd_info.get("resources", []),
                }
                modern_skill_name, legacy_skill_name = self._skill_names_for_command(cmd_name)
                restore_index.setdefault(modern_skill_name, restore_info)
                if legacy_skill_name != modern_skill_name:
                    restore_index.setdefault(legacy_skill_name, restore_info)

        return restore_index

    @project_registration
    def _register_skills(
        self,
        manifest: "PresetManifest",
        preset_dir: Path,
        *,
        target_dir: Optional[Path] = None,
        target_agent: Optional[str] = None,
        only_skill_names: Optional[Set[str]] = None,
    ) -> Dict[str, List[str]]:
        """Generate SKILL.md files for preset command overrides.

        For every command template in the preset, checks whether a
        corresponding skill already exists in any detected skills
        directory.  If so, the skill is overwritten with content derived
        from the preset's command file.  This ensures that presets that
        override commands also propagate to the agentskills.io skill
        layer when skills mode was used during project initialisation.

        Args:
            manifest: Preset manifest.
            preset_dir: Installed preset directory.
            target_dir: Explicit skills directory to render into, instead
                of resolving the currently active one. Used by
                ``_reconcile_skills`` to restore a surviving preset's
                override into a historical (currently inactive) agent's
                directory that removal of a higher-priority preset just
                reverted (#2948).
            target_agent: Explicit agent name to render for, paired with
                ``target_dir``. When set, skills are only ever restored
                into already-tracked directories/names — brand-new skill
                subdirectories are never created for a non-active,
                explicitly targeted directory (that creation path is only
                meaningful for the currently active agent).
            only_skill_names: When given, write only these skill
                directory names; any other existing modern or legacy
                skill for the same command is left untouched.

        Returns:
            ``{agent_name: [skill_name, ...]}`` for the single active
            agent skills were written for (empty if none were written),
            matching the shape ``registered_commands`` already uses so the
            two can be tracked/restored consistently (#2948).
        """
        command_templates = [
            t for t in manifest.templates if t.get("type") == "command"
        ]
        if not command_templates:
            return {}

        # Preset command templates are self-contained and render as skills
        # regardless of whether a like-named extension is installed — the same
        # rule _register_commands() uses. No ``speckit.<ns>.<cmd>`` name-shape
        # filtering; the per-command loop below skips anything without a target
        # skill directory.
        skills_dir = target_dir if target_dir is not None else self._get_skills_dir()
        if not skills_dir:
            return {}

        resolver = PresetResolver(self.project_root)

        from .. import SKILL_DESCRIPTIONS, load_init_options
        from ..integrations import get_integration
        from ..shared_infra import _write_shared_text

        init_opts = load_init_options(self.project_root)
        if not isinstance(init_opts, dict):
            init_opts = {}
        selected_ai = target_agent if target_agent is not None else init_opts.get("ai")
        if not isinstance(selected_ai, str) or not selected_ai:
            return {}
        # A target_dir/target_agent call reconciles an explicitly-known,
        # already-tracked directory (see _reconcile_skills) rather than the
        # currently active agent, so ai_skills_enabled must not be derived
        # from the *current* project-wide toggle for that other agent — it
        # only controls whether brand-new skill subdirectories may be
        # created below, which is only meaningful for the active agent.
        ai_skills_enabled = target_agent is None and is_ai_skills_enabled(init_opts)
        registrar = self._command_registrar()
        integration = get_integration(selected_ai)
        agent_config = registrar.AGENT_CONFIGS.get(selected_ai, {})
        # Native skill agents (e.g. codex/kimi/agy/trae) materialize brand-new
        # preset skills in _register_commands() because their detected agent
        # directory is already the skills directory. This flag is only for
        # command-backed agents that also mirror commands into skills.
        create_missing_skills = ai_skills_enabled and agent_config.get("extension") != "/SKILL.md"

        written: List[str] = []

        for cmd_tmpl in command_templates:
            cmd_name = cmd_tmpl["name"]
            cmd_file_rel = cmd_tmpl["file"]
            source_file = preset_dir / cmd_file_rel
            if not source_file.exists():
                continue

            # Use composed content if available (written by _register_commands
            # for commands with non-replace strategies), otherwise the original.
            composed_file = preset_dir / ".composed" / f"{cmd_name}.md"
            if composed_file.exists():
                source_file = composed_file

            # Derive the short command name (e.g. "specify" from "speckit.specify")
            raw_short_name = cmd_name
            if raw_short_name.startswith("speckit."):
                raw_short_name = raw_short_name[len("speckit."):]
            short_name = raw_short_name.replace(".", "-")
            skill_name, legacy_skill_name = self._skill_names_for_command(cmd_name)
            skill_title = self._skill_title_from_command(cmd_name)

            # Only overwrite skills that already exist under skills_dir,
            # including Kimi native skills when ai_skills is false.
            # If both modern and legacy directories exist, update both.
            target_skill_names: List[str] = []
            if (skills_dir / skill_name).is_dir():
                target_skill_names.append(skill_name)
            if legacy_skill_name != skill_name and (skills_dir / legacy_skill_name).is_dir():
                target_skill_names.append(legacy_skill_name)
            if not target_skill_names and create_missing_skills:
                missing_skill_dir = skills_dir / skill_name
                if not missing_skill_dir.exists():
                    target_skill_names.append(skill_name)
            if only_skill_names is not None:
                target_skill_names = [
                    name for name in target_skill_names if name in only_skill_names
                ]
            if not target_skill_names:
                continue

            # Parse the command file
            content = source_file.read_text(encoding="utf-8")
            frontmatter, body = registrar.parse_frontmatter(content)

            # A composition-strategy command (wrap/prepend/append) needs a
            # base layer to compose onto. When _register_commands produced no
            # composed file for it and the stack still has no base
            # (resolve_content is None) — e.g. the command it wraps comes from
            # an extension that isn't installed — rendering the raw preset
            # fragment as a skill would emit broken output: a literal
            # {CORE_TEMPLATE} for wrap, or only the preset's own fragment for
            # prepend/append. Skip it here too so command mode and skills mode
            # agree (mirrors _register_commands, which skips the same command).
            # _register_commands already warned for this command in the same
            # pass, so the skip is silent here to avoid a duplicate warning.
            effective_strategy = (
                cmd_tmpl.get("strategy")
                or frontmatter.get("strategy")
                or "replace"
            )
            if (
                effective_strategy != "replace"
                and not composed_file.exists()
                and resolver.resolve_content(cmd_name, "command") is None
            ):
                continue

            if frontmatter.get("strategy") == "wrap":
                body, core_frontmatter = _substitute_core_template(body, cmd_name, self.project_root, registrar)
                frontmatter = dict(frontmatter)
                for key in ("scripts", "agent_scripts", "argument-hint"):
                    if key not in frontmatter and key in core_frontmatter:
                        frontmatter[key] = core_frontmatter[key]

            original_desc = frontmatter.get("description", "")
            enhanced_desc = original_desc or SKILL_DESCRIPTIONS.get(
                short_name,
                f"Spec-kit workflow command: {short_name}",
            )
            frontmatter = dict(frontmatter)
            frontmatter["description"] = enhanced_desc
            body = registrar.resolve_skill_placeholders(
                selected_ai, frontmatter, body, self.project_root
            )
            body = self._resolve_skill_command_refs(body, registrar, selected_ai, self.project_root)

            for target_skill_name in target_skill_names:
                skill_subdir = skills_dir / target_skill_name
                if skill_subdir.exists() and not skill_subdir.is_dir():
                    continue
                # Validate (and create, if missing) the skill's own
                # subdirectory under the same symlink guard as its parent —
                # is_dir() above follows symlinks, so a symlinked subdir
                # with a real parent would otherwise slip through and have
                # SKILL.md written through it to an arbitrary location (#2948).
                if not self._validate_skill_subdir(
                    skill_subdir, create=True, skills_root=skills_dir
                ):
                    continue
                frontmatter_data = registrar.build_skill_frontmatter(
                    selected_ai,
                    target_skill_name,
                    enhanced_desc,
                    f"preset:{manifest.id}",
                    version=manifest.version,
                )
                registrar.apply_argument_hint(frontmatter, frontmatter_data, integration)
                frontmatter_text = dump_frontmatter(frontmatter_data)
                skill_content = (
                    f"---\n"
                    f"{frontmatter_text}\n"
                    f"---\n\n"
                    f"# Speckit {skill_title} Skill\n\n"
                    f"{body}\n"
                )
                if integration is not None and hasattr(integration, "post_process_skill_content"):
                    skill_content = integration.post_process_skill_content(
                        skill_content
                    )

                skill_file = skill_subdir / "SKILL.md"
                _write_shared_text(
                    skills_dir, skill_file, skill_content
                )
                written.append(target_skill_name)
                self._merge_pack_registered_skills(
                    manifest.id, {selected_ai: [target_skill_name]}
                )

        return {selected_ai: written} if written else {}

    def _infer_legacy_skill_provenance(
        self, skill_names: List[str], pack_id: str, fallback_agent: str
    ) -> Dict[str, List[str]]:
        """Infer per-agent ownership of a legacy flat-list ``registered_skills`` value.

        Pre-#2948 registries recorded ``registered_skills`` as a flat list
        with no record of which agent directory each name was actually
        written under. Blindly attributing every name to ``fallback_agent``
        (the agent currently being processed) loses the real writer whenever
        the *first* operation after upgrading is a direct switch to a
        *different* agent — e.g. a legacy Copilot override (written while
        Copilot was active with ``ai_skills`` enabled) followed directly by
        ``integration use claude``, with no intervening rescaffold for
        Copilot — permanently orphaning Copilot's override on later
        removal.

        Every project-local configured integration's skills directory is probed (via
        the same safe, symlink-validated helpers used for
        restore/removal), not only agents whose registrar config is
        statically ``/SKILL.md``-only: a command-backed agent (e.g.
        Copilot, whose command extension is ``.agent.md``) renders its
        preset overrides as ``SKILL.md`` files exactly like a native
        skill-only agent whenever it was the active agent with
        ``ai_skills`` enabled, so excluding it would miss real,
        preset-owned provenance and misattribute it to whichever agent
        happens to be processed first. Each directory is probed for a
        ``SKILL.md`` whose frontmatter records this exact preset as the
        owner (``metadata.source == "preset:<pack_id>"``, the same marker
        :meth:`_register_skills` writes) — this marker check is what keeps
        the broadened probe from falsely attributing ownership to an
        agent's directory that never actually held this preset's override
        (e.g. a command-mode agent that never rendered skills, or an
        unrelated skill of the same name). A name can legitimately be
        found under more than one agent's directory — the preset may have
        been active while the user switched between several agents before
        provenance tracking existed — so every matching agent is recorded,
        not just the first. Names that can't be matched to any directory
        (e.g. the file was deleted out of band) fall back to
        ``fallback_agent``, preserving the previous best-effort behaviour
        for the unrecoverable case.
        """

        registrar = self._command_registrar()
        candidate_agents = sorted(registrar.AGENT_CONFIGS)

        # Multiple agent names can resolve to the same physical directory
        # (e.g. agy/amp/codex/zed all use .agents/skills); group by
        # directory so each is probed once and attributed to a single
        # deterministic canonical agent name, matching the tie-break
        # already used by _unregister_skills's directory grouping. Deliberately
        # keep the unresolved path (matching what _safe_skills_dir_for_agent
        # already validated) rather than calling .resolve() here: on macOS
        # /var is itself a symlink to /private/var, so resolving would make
        # this path diverge from self.project_root's own resolution state
        # and make every subsequent containment check in
        # _validate_skill_subdir() spuriously fail.
        dir_to_agents: Dict[Path, List[str]] = {}
        for agent_name in candidate_agents:
            skills_dir = self._safe_skills_dir_for_agent(agent_name)
            if skills_dir is None:
                continue
            # Only project-local skills directories are eligible: the
            # legacy provenance markers don't record which project owns a
            # skill under a home directory, so deletion stays restricted
            # to the project root. Revisit if provenance ever records the
            # owning project.
            if not Path(os.path.abspath(skills_dir)).is_relative_to(
                Path(os.path.abspath(self.project_root))
            ):
                continue
            dir_to_agents.setdefault(skills_dir, []).append(agent_name)

        marker = f"preset:{pack_id}"
        # Filter unsafe names once, up front, rather than only inside the
        # matching loop: any name skipped there would otherwise still
        # land in "unmatched" below and get blindly attributed to
        # fallback_agent anyway, defeating the guard entirely (#2948).
        safe_skill_names = [
            name for name in skill_names if self._is_safe_registry_skill_name(name)
        ]
        inferred: Dict[str, List[str]] = {}
        matched_names: set = set()
        for resolved_dir, agents in dir_to_agents.items():
            canonical_agent = fallback_agent if fallback_agent in agents else sorted(agents)[0]
            for name in safe_skill_names:
                skill_subdir = resolved_dir / name
                if not self._validate_skill_subdir(
                    skill_subdir, create=False, skills_root=resolved_dir
                ):
                    continue
                skill_file = skill_subdir / "SKILL.md"
                if not skill_file.is_file():
                    continue
                try:
                    content = skill_file.read_text(encoding="utf-8")
                except (OSError, UnicodeDecodeError):
                    continue
                frontmatter, _ = registrar.parse_frontmatter(content)
                skill_metadata = frontmatter.get("metadata")
                source = (
                    skill_metadata.get("source")
                    if isinstance(skill_metadata, dict)
                    else None
                )
                if source == marker:
                    inferred.setdefault(canonical_agent, []).append(name)
                    matched_names.add(name)

        unmatched = [name for name in safe_skill_names if name not in matched_names]
        if unmatched and fallback_agent:
            fallback_names = inferred.setdefault(fallback_agent, [])
            for name in unmatched:
                if name not in fallback_names:
                    fallback_names.append(name)

        return inferred

    @staticmethod
    def _normalize_registered_skills(
        value: Any, fallback_agent: Optional[str] = None
    ) -> Dict[str, List[str]]:
        """Normalize a ``registered_skills`` registry value to per-agent form.

        The registry stores ``registered_skills`` as ``Dict[str, List[str]]``
        (agent name -> skill names actually written for that agent),
        mirroring ``registered_commands``. Older registries predate that
        provenance and stored a flat ``List[str]`` with no record of which
        agent directory the names were written under; since that can't be
        recovered, ``fallback_agent`` (when given) attributes the legacy
        list to the agent currently being processed so the format
        self-migrates on the next write. Without a fallback agent, legacy
        lists are dropped rather than guessed at.

        Callers that can identify the owning preset (i.e. have a
        ``pack_id``) should prefer :meth:`_infer_legacy_skill_provenance`
        for a legacy flat-list value instead, which probes on-disk
        provenance rather than assuming ``fallback_agent`` wrote every name.
        """
        if isinstance(value, dict):
            return {
                agent: list(names)
                for agent, names in value.items()
                if isinstance(agent, str) and isinstance(names, list)
            }
        if isinstance(value, list) and value and fallback_agent:
            return {fallback_agent: [n for n in value if isinstance(n, str)]}
        return {}

    def _safe_skills_dir_for_agent(self, agent_name: str) -> Optional[Path]:
        """Resolve ``agent_name``'s skills directory, validated for safety.

        Unlike :meth:`_get_skills_dir` (which resolves only the *currently
        active* integration via init-options), this resolves an arbitrary
        agent's directory from persisted provenance so a preset's skill
        registrations can be restored/cleaned up under an agent that isn't
        currently active. The candidate directory is validated through the
        project's shared symlink/containment guard before any file in it is
        touched; directories that don't exist or fail validation are
        skipped rather than raising.
        """
        from ..shared_infra import _ensure_safe_shared_directory

        if agent_name not in self._command_registrar().AGENT_CONFIGS:
            return None
        skills_dir = self._resolve_agent_skills_dir(agent_name)
        validation_root = self._skills_validation_root(skills_dir)
        if validation_root is None:
            return None
        try:
            _ensure_safe_shared_directory(
                validation_root, skills_dir,
                create=False, context="preset skills directory",
            )
        except (ValueError, OSError):
            return None
        return skills_dir

    @staticmethod
    def _is_safe_registry_skill_name(name: Any) -> bool:
        """Validate a registry-provided skill name is a single safe path component.

        ``registered_skills`` entries are persisted registry data, not
        derived from the current preset manifest, so a corrupted or
        maliciously edited registry could contain an absolute path, a
        multi-segment path (containing ``/`` or ``\\``), or a traversal
        component (``"."``/``".."``) instead of a plain skill directory
        name. Any of these — if joined directly onto a skills directory —
        can escape the intended skill subtree while still resolving to a
        location inside the project root, which is enough to pass the
        parent-directory containment/symlink check alone (#2948). This
        centralizes the single boundary check every preset cleanup and
        provenance loop that consumes registry-provided skill names must
        apply before ever constructing a path from one.
        """
        if not isinstance(name, str) or not name:
            return False
        if name in (".", ".."):
            return False
        candidate = Path(name)
        if candidate.is_absolute():
            return False
        if len(candidate.parts) != 1:
            return False
        if candidate.name != name:
            return False
        return True

    def _validate_skill_subdir(
        self,
        skill_subdir: Path,
        *,
        create: bool,
        skills_root: Optional[Path] = None,
    ) -> bool:
        """Validate a single skill's subdirectory is symlink-free.

        Unlike :meth:`_safe_skills_dir_for_agent` (which only validates the
        *parent* skills directory), this validates the skill's own
        subdirectory — e.g. ``.claude/skills/speckit-specify`` — so a
        symlink planted at that level (with a safe parent) can't be used to
        write or delete through to a location outside the project. Shared by
        both the registration path (``create=True``, so a missing directory
        is created component-by-component under the same guard) and the
        restore/removal path (``create=False``, so a missing directory is
        left for the caller's own existence check to skip). Returns
        ``False`` rather than raising when the path escapes the project
        root or crosses a symlink. ``skills_root`` supplies the trusted
        agent output boundary for native global skill integrations such as
        Hermes; project-local callers default to ``self.project_root``.
        """
        from ..shared_infra import (
            _ensure_safe_shared_directory,
            _validate_safe_shared_directory,
        )

        validation_root = skills_root or self.project_root
        if validation_root.is_symlink():
            return False
        try:
            if create:
                _ensure_safe_shared_directory(
                    validation_root, skill_subdir,
                    create=True, context="preset skill directory",
                )
            else:
                _validate_safe_shared_directory(
                    validation_root, skill_subdir
                )
        except (ValueError, OSError):
            return False
        return True

    def _unregister_skills(
        self,
        registered_skills: Union[Dict[str, List[str]], List[str]],
        preset_dir: Union[Path, str],
        *,
        additional_owned_sources: Optional[Dict[str, str]] = None,
        restore_from_bundled_core: bool = False,
    ) -> Dict[Path, tuple[Optional[str], List[str]]]:
        """Restore original SKILL.md files after a preset is removed.

        For each skill that was overridden by the preset, attempts to
        regenerate the skill from the core command template.  If no core
        template exists, the skill directory is removed.

        Args:
            restore_from_bundled_core: When True, a missing project-local
                core template (the common case — ``specify init`` never
                populates ``.specify/templates/commands``) falls back to
                the bundled core_pack/repo-root templates so the skill is
                restored instead of deleted (#3928). Callers that are
                retiring a skill because its command now renders elsewhere
                (a command file superseding it) must leave this False so
                the skill is removed rather than resurrected with core
                content that would duplicate the winning command.

        ``registered_skills`` records exactly which agent directories this
        preset actually wrote to (see :meth:`_register_skills`), so removal
        restores precisely those directories rather than guessing at every
        skill-mode agent that happens to exist on disk. Each directory is
        re-resolved and safety-validated at removal time (see
        :meth:`_safe_skills_dir_for_agent`) since it may belong to an agent
        that isn't currently active.

        Args:
            registered_skills: Per-agent skill names written by the preset
                (``{agent_name: [skill_name, ...]}``), or a legacy flat
                ``List[str]`` from a registry written before this
                provenance tracking existed.
            preset_dir: The preset's installed directory (may already be deleted).
            additional_owned_sources: Generated non-preset source markers
                that this cleanup may also replace for specific skill names.

        Returns:
            ``{skills_dir: (renderer_agent, managed_skill_names)}`` for
            every directory and skill name actually restored or removed.
        """
        if not registered_skills:
            return {}

        pack_id = preset_dir if isinstance(preset_dir, str) else preset_dir.name

        if isinstance(registered_skills, dict):
            from .. import load_init_options

            init_opts = load_init_options(self.project_root)
            active_agent = init_opts.get("ai") if isinstance(init_opts, dict) else None
            if not isinstance(active_agent, str) or not active_agent:
                active_agent = None

            # Multiple integration keys can share the same physical
            # directory (e.g. agy/codex/zed all resolve to
            # ``.agents/skills``). Restoring that directory once per
            # recorded agent would have each pass's agent-specific
            # rendering (frontmatter, post-processing) overwrite the
            # previous one, with whichever agent is iterated *last* silently
            # winning regardless of which agent is actually active. Group
            # provenance by resolved directory so each physical directory is
            # restored exactly once, using the active agent's renderer when
            # it shares that directory (otherwise any recorded owner,
            # chosen deterministically).
            groups: Dict[Path, Dict[str, Any]] = {}
            for agent_name, skill_names in registered_skills.items():
                if not skill_names:
                    continue
                skills_dir = self._safe_skills_dir_for_agent(agent_name)
                if skills_dir is None:
                    continue
                group = groups.setdefault(skills_dir, {"agents": [], "names": []})
                group["agents"].append(agent_name)
                for name in skill_names:
                    if (
                        self._is_safe_registry_skill_name(name)
                        and name not in group["names"]
                    ):
                        group["names"].append(name)

            restored: Dict[Path, tuple[Optional[str], List[str]]] = {}
            for skills_dir, group in groups.items():
                agents = group["agents"]
                renderer_agent = (
                    active_agent if active_agent in agents else sorted(agents)[0]
                )
                mutated_names = self._unregister_skills_in_dir(
                    group["names"],
                    skills_dir,
                    renderer_agent,
                    pack_id=pack_id,
                    additional_owned_sources=additional_owned_sources,
                    restore_from_bundled_core=restore_from_bundled_core,
                )
                if mutated_names:
                    restored[skills_dir] = (
                        renderer_agent,
                        mutated_names,
                    )
            return restored

        # Legacy flat-list format: no record of which agent directory these
        # names were written under, so best-effort restore is limited to the
        # currently active agent's directory (the pre-provenance behaviour).
        skills_dir = self._get_skills_dir()
        if not skills_dir:
            return {}
        from .. import load_init_options

        init_opts = load_init_options(self.project_root)
        if not isinstance(init_opts, dict):
            init_opts = {}
        selected_ai = init_opts.get("ai")
        selected_ai = selected_ai if isinstance(selected_ai, str) else None
        safe_names = [
            name
            for name in registered_skills
            if self._is_safe_registry_skill_name(name)
        ]
        mutated_names = self._unregister_skills_in_dir(
            safe_names,
            skills_dir,
            selected_ai,
            pack_id=pack_id,
            additional_owned_sources=additional_owned_sources,
            restore_from_bundled_core=restore_from_bundled_core,
        )
        return (
            {skills_dir: (selected_ai, mutated_names)}
            if mutated_names
            else {}
        )

    def _delete_agent_preset_skills(
        self, agent_name: str, skill_names: List[str], pack_id: str
    ) -> None:
        """Delete still-preset-owned skills when an agent is deactivated."""
        skills_dir = self._safe_skills_dir_for_agent(agent_name)
        if skills_dir is None:
            return


        registrar = self._command_registrar()
        marker = f"preset:{pack_id}"
        override_sources: Dict[str, str] = {}
        manifest = PresetResolver(self.project_root)._get_manifest(
            self.presets_dir / pack_id
        )
        if manifest is not None:
            for template in manifest.templates:
                command_name = template.get("name")
                if (
                    template.get("type") == "command"
                    and isinstance(command_name, str)
                ):
                    for skill_name in self._skill_names_for_command(
                        command_name
                    ):
                        override_sources[skill_name] = (
                            f"override:{command_name}"
                        )
        for skill_name in skill_names:
            if not self._is_safe_registry_skill_name(skill_name):
                continue
            skill_subdir = skills_dir / skill_name
            if not self._validate_skill_subdir(
                skill_subdir, create=False, skills_root=skills_dir
            ):
                continue
            skill_file = skill_subdir / "SKILL.md"
            if not skill_file.is_file():
                continue
            try:
                content = skill_file.read_text(encoding="utf-8")
            except (OSError, UnicodeDecodeError):
                continue
            frontmatter, _ = registrar.parse_frontmatter(content)
            metadata = frontmatter.get("metadata")
            source = (
                metadata.get("source")
                if isinstance(metadata, dict)
                else None
            )
            owned_sources = {marker}
            override_source = override_sources.get(skill_name)
            if override_source:
                owned_sources.add(override_source)
            if source in owned_sources:
                from ..integrations._file_changes import unlink_in_directory

                unlink_in_directory(
                    skill_file,
                    root=self.project_root if skill_file.is_relative_to(self.project_root) else skills_dir,
                )

    @staticmethod
    def _warn_unrestored_skill(
        skill_name: str, source_file: Path, exc: BaseException
    ) -> None:
        """Warn that a skill kept preset content because its restore source is unreadable.

        Skipping the restore is the safe recovery — the alternative branch
        deletes the skill outright — but it is still a partial removal: the
        preset directory and registry entry go away while this ``SKILL.md``
        keeps the removed preset's content, and reconciliation never revisits
        it because the name is left out of ``mutated_names``. Name the skill
        and the source so the condition is actionable instead of silent.
        """
        import warnings

        warnings.warn(
            f"Skill '{skill_name}' still contains the removed preset's content: "
            f"its restore source '{source_file}' could not be read "
            f"({exc.__class__.__name__}: {exc}). The skill was left in place "
            f"rather than deleted. Fix or remove that file and re-run "
            f"'specify preset add'/'specify preset remove' to refresh it.",
            stacklevel=2,
        )

    @staticmethod
    def _warn_unrestored_skill_resources(
        skill_name: str, extension_dir: Path, exc: BaseException
    ) -> None:
        """Warn that a skill kept preset content because its resources are unresolved.

        The command file itself was read; the extension's declared ``resources``
        no longer resolve. As for an unreadable source, leaving the skill in
        place is the safe recovery, so say what is wrong and where to fix it.
        """
        import warnings

        warnings.warn(
            f"Skill '{skill_name}' still contains the removed preset's content: "
            f"the resources declared by its extension command could not be "
            f"resolved in '{extension_dir}' ({exc.__class__.__name__}: {exc}). "
            f"The skill was left in place rather than deleted. Restore the "
            f"missing resource in that extension or fix its 'resources' in "
            f"extension.yml, then re-run 'specify preset add'/'specify preset "
            f"remove' to refresh it.",
            stacklevel=2,
        )

    @project_registration
    def _unregister_skills_in_dir(
        self,
        skill_names: List[str],
        skills_dir: Path,
        selected_ai: Optional[str],
        *,
        pack_id: Optional[str] = None,
        additional_owned_sources: Optional[Dict[str, str]] = None,
        restore_from_bundled_core: bool = False,
    ) -> List[str]:
        """Restore original SKILL.md files within a single skills directory.

        Args:
            skill_names: List of skill names written by the preset.
            skills_dir: The skills directory to restore within.
            selected_ai: The agent name that owns ``skills_dir``, used for
                placeholder resolution and argument-hint formatting.
            additional_owned_sources: Generated non-preset source markers
                accepted as owned for specific skill names.
            restore_from_bundled_core: See ``_unregister_skills``.

        Returns:
            Skill names whose files were restored or removed.
        """
        from .. import SKILL_DESCRIPTIONS, get_speckit_version
        from ..integrations import get_integration
        from ..shared_infra import _write_shared_text

        # Locate core command templates from the project's installed templates
        core_templates_dir = self.project_root / ".specify" / "templates" / "commands"
        registrar = self._command_registrar()
        integration = get_integration(selected_ai) if isinstance(selected_ai, str) else None
        extension_restore_index = self._build_extension_skill_restore_index()
        mutated_names: List[str] = []

        for skill_name in skill_names:
            # Guard against a corrupted/malicious registry entry: a
            # registered_skills name is persisted data, not derived from
            # the current manifest, so it must be validated as a single,
            # relative, non-"."/".." path component before ever being
            # joined onto skills_dir. Without this, an absolute name
            # discards skills_dir entirely (Path's "/" operator drops the
            # left side for an absolute right side) or a multi-component
            # name containing ".." can resolve to a different, unrelated
            # directory that still happens to be inside the project root
            # — passing the containment-only symlink guard below and
            # letting removal overwrite/delete it (#2948).
            if not self._is_safe_registry_skill_name(skill_name):
                continue

            # Derive command name from skill name (speckit-specify -> specify)
            short_name = skill_name
            if short_name.startswith("speckit-"):
                short_name = short_name[len("speckit-"):]
            elif short_name.startswith("speckit."):
                short_name = short_name[len("speckit."):]

            skill_subdir = skills_dir / skill_name
            skill_file = skill_subdir / "SKILL.md"
            if not skill_subdir.is_dir():
                continue
            # is_dir() follows symlinks, so a symlinked skill subdirectory
            # (with a safe, non-symlinked parent) would otherwise slip past
            # _safe_skills_dir_for_agent's parent-only check and have
            # writes/removals operate through it (#2948).
            if not self._validate_skill_subdir(
                skill_subdir, create=False, skills_root=skills_dir
            ):
                continue
            if not skill_file.is_file():
                # Only manage directories that contain the expected skill entrypoint.
                continue
            if pack_id is not None:
                try:
                    current_content = skill_file.read_text(encoding="utf-8")
                except (OSError, UnicodeDecodeError):
                    continue
                current_frontmatter, _ = registrar.parse_frontmatter(current_content)
                current_metadata = current_frontmatter.get("metadata")
                current_source = (
                    current_metadata.get("source")
                    if isinstance(current_metadata, dict)
                    else None
                )
                owned_sources = {f"preset:{pack_id}"}
                if additional_owned_sources:
                    additional_source = additional_owned_sources.get(
                        skill_name
                    )
                    if additional_source:
                        owned_sources.add(additional_source)
                if current_source not in owned_sources:
                    continue

            extension_restore = extension_restore_index.get(skill_name)

            # Try to find the core command template. Project-local overrides
            # in core_templates_dir take precedence, but that directory is
            # rarely populated — the real core commands ship in the bundled
            # core_pack (wheel install) or the repo-root templates/ tree
            # (source checkout). Callers that want a genuine restore (a
            # preset was removed outright, not superseded by another
            # renderer) opt into that fallback via restore_from_bundled_core
            # so the skill is restored instead of deleted (#3928). An
            # installed extension providing a core-named command resolves
            # ahead of bundled core elsewhere, so skip the bundled fallback
            # when an extension restore exists — otherwise it would win
            # over the higher-priority extension layer below.
            core_file = core_templates_dir / f"{short_name}.md"
            if (
                not core_file.exists()
                and restore_from_bundled_core
                and extension_restore is None
            ):
                from .. import _locate_core_pack, _repo_root

                _core_pack = _locate_core_pack()
                if _core_pack is not None:
                    core_file = _core_pack / "commands" / f"{short_name}.md"
                else:
                    core_file = _repo_root() / "templates" / "commands" / f"{short_name}.md"
            if not core_file.exists():
                core_file = None

            if core_file:
                # Restore from core template. An unreadable/undecodable
                # source cannot produce restored content, so leave the
                # existing skill untouched rather than leaking a raw
                # OSError/UnicodeDecodeError out of `preset remove` — and
                # rather than falling through to the removal below, which
                # would delete a skill precisely when its replacement
                # cannot be generated. Matches the `continue` guards above
                # (unsafe name, missing subdir, foreign owner), which also
                # skip without recording the name as mutated.
                try:
                    content = core_file.read_text(encoding="utf-8")
                except (OSError, UnicodeDecodeError) as exc:
                    self._warn_unrestored_skill(skill_name, core_file, exc)
                    continue
                frontmatter, body = registrar.parse_frontmatter(content)
                if isinstance(selected_ai, str):
                    body = registrar.resolve_skill_placeholders(
                        selected_ai, frontmatter, body, self.project_root
                    )
                    body = self._resolve_skill_command_refs(
                        body, registrar, selected_ai, self.project_root
                    )

                original_desc = frontmatter.get("description", "")
                enhanced_desc = original_desc or SKILL_DESCRIPTIONS.get(
                    short_name,
                    f"Spec-kit workflow command: {short_name}",
                )

                frontmatter_data = registrar.build_skill_frontmatter(
                    selected_ai if isinstance(selected_ai, str) else "",
                    skill_name,
                    enhanced_desc,
                    f"templates/commands/{short_name}.md",
                    version=get_speckit_version(),
                )
                registrar.apply_argument_hint(frontmatter, frontmatter_data, integration)
                frontmatter_text = dump_frontmatter(frontmatter_data)
                skill_title = self._skill_title_from_command(short_name)
                skill_content = (
                    f"---\n"
                    f"{frontmatter_text}\n"
                    f"---\n\n"
                    f"# Speckit {skill_title} Skill\n\n"
                    f"{body}\n"
                )
                if integration is not None and hasattr(integration, "post_process_skill_content"):
                    skill_content = integration.post_process_skill_content(
                        skill_content
                    )
                _write_shared_text(skills_dir, skill_file, skill_content)
                mutated_names.append(skill_name)
                continue

            if extension_restore:
                # Same boundary as the core-template branch above: an
                # unreadable extension source leaves the skill in place
                # instead of crashing or being deleted.
                try:
                    content = extension_restore["source_file"].read_text(encoding="utf-8")
                except (OSError, UnicodeDecodeError) as exc:
                    self._warn_unrestored_skill(
                        skill_name, extension_restore["source_file"], exc
                    )
                    continue
                frontmatter, body = registrar.parse_frontmatter(content)
                resources = extension_restore.get("resources", [])
                resolved_resources = []
                if resources:
                    from ..extensions import ValidationError
                    from ..extensions._skill_resources import resolve_skill_resources

                    try:
                        resolved_resources = resolve_skill_resources(
                            extension_restore["extension_dir"], resources
                        )
                    except ValidationError as exc:
                        self._warn_unrestored_skill_resources(
                            skill_name, extension_restore["extension_dir"], exc
                        )
                        continue
                else:
                    body = registrar.rewrite_extension_paths(
                        body, extension_restore["extension_id"],
                        extension_restore["extension_dir"],
                    )
                if isinstance(selected_ai, str):
                    body = registrar.resolve_skill_placeholders(
                        selected_ai, frontmatter, body, self.project_root,
                        rewrite_paths=not bool(resources),
                    )
                    body = self._resolve_skill_command_refs(
                        body, registrar, selected_ai, self.project_root
                    )

                command_name = extension_restore["command_name"]
                title_name = self._skill_title_from_command(command_name)

                frontmatter_data = registrar.build_skill_frontmatter(
                    selected_ai if isinstance(selected_ai, str) else "",
                    skill_name,
                    frontmatter.get("description", f"Extension command: {command_name}"),
                    extension_restore["source"],
                    author=extension_restore.get("author", "github-spec-kit"),
                    version=extension_restore.get("version"),
                )
                registrar.apply_argument_hint(frontmatter, frontmatter_data, integration)
                frontmatter_text = dump_frontmatter(frontmatter_data)
                skill_content = (
                    f"---\n"
                    f"{frontmatter_text}\n"
                    f"---\n\n"
                    f"# {title_name} Skill\n\n"
                    f"{body}\n"
                )
                if integration is not None and hasattr(integration, "post_process_skill_content"):
                    skill_content = integration.post_process_skill_content(
                        skill_content
                    )
                _write_shared_text(skills_dir, skill_file, skill_content)
                if resources:
                    import copy
                    from ..extensions import ExtensionRegistry
                    from ..extensions._skill_resources import (
                        deliver_skill_resources, recorded_resource_hashes,
                    )

                    registry = ExtensionRegistry(self.project_root / ".specify" / "extensions")
                    ext_id = extension_restore["extension_id"]
                    metadata = registry.get(ext_id)
                    previous = recorded_resource_hashes(metadata)
                    hashes = copy.deepcopy(previous)
                    deliver_skill_resources(
                        self.project_root, ext_id, skills_dir, skill_name,
                        extension_restore["extension_dir"], resolved_resources, previous, hashes,
                    )
                    if metadata is not None and hashes != previous:
                        registry.update(ext_id, {"skill_resource_hashes": hashes})
                mutated_names.append(skill_name)
            else:
                # No core or extension template — remove only the generated file
                from ..integrations._file_changes import unlink_in_directory

                unlink_in_directory(
                    skill_file,
                    root=self.project_root if skill_file.is_relative_to(self.project_root) else skills_dir,
                )
                mutated_names.append(skill_name)

        return mutated_names


===== ARQUIVO: src/specify_cli/presets/_manifest.py =====
"""Preset manifest validation and domain errors (private implementation)."""

import hashlib
import os
import re
from pathlib import Path
from typing import Any, Dict, List

import yaml
from packaging import version as pkg_version
from packaging.specifiers import InvalidSpecifier, SpecifierSet

from ..markdown_sections import validate_section_selector

class PresetError(Exception):
    """Base exception for preset-related errors."""
    pass


class PresetValidationError(PresetError):
    """Raised when preset manifest validation fails."""
    pass


class PresetSectionValidationError(PresetValidationError):
    """Section declarations must never fall back to whole-file replacement."""


class PresetCompatibilityError(PresetError):
    """Raised when preset is incompatible with current environment."""
    pass


VALID_PRESET_TEMPLATE_TYPES = {"template", "command", "script"}
VALID_PRESET_STRATEGIES = {"replace", "prepend", "append", "wrap", "replace-section"}
# Scripts only support replace and wrap (prepend/append don't make semantic sense for executable code)
VALID_SCRIPT_STRATEGIES = {"replace", "wrap"}


class PresetManifest:
    """Represents and validates a preset manifest (preset.yml)."""

    SCHEMA_VERSION = "1.0"
    REQUIRED_FIELDS = ["schema_version", "preset", "requires", "provides"]

    def __init__(self, manifest_path: Path):
        """Load and validate preset manifest.

        Args:
            manifest_path: Path to preset.yml file

        Raises:
            PresetValidationError: If manifest is invalid
        """
        self.path = manifest_path
        self.data = self._load_yaml(manifest_path)
        provides = self.data.get("provides")
        entries = provides.get("templates") if isinstance(provides, dict) else None
        section_metadata = isinstance(entries, list) and any(
            isinstance(entry, dict) and (
                "selector" in entry
                or (
                    isinstance(entry.get("strategy"), str)
                    and entry["strategy"].lower() == "replace-section"
                )
            )
            for entry in entries
        )
        try:
            self._validate()
        except PresetValidationError as exc:
            if section_metadata:
                raise PresetSectionValidationError(str(exc)) from exc
            raise

    def _load_yaml(self, path: Path) -> dict:
        """Load YAML file safely."""
        try:
            with open(path, 'r', encoding='utf-8') as f:
                data = yaml.safe_load(f)
        except yaml.YAMLError as e:
            raise PresetValidationError(f"Invalid YAML in {path}: {e}")
        except FileNotFoundError:
            raise PresetValidationError(f"Manifest not found: {path}")
        except UnicodeDecodeError as e:
            raise PresetValidationError(
                f"Manifest is not valid UTF-8: {path} ({e.reason} at byte {e.start})"
            )
        except OSError as e:
            raise PresetValidationError(f"Could not read manifest {path}: {e}")
        if data is None:
            return {}
        if not isinstance(data, dict):
            raise PresetValidationError(
                f"Manifest must be a YAML mapping, got {type(data).__name__}: {path}"
            )
        return data

    def _validate(self):
        """Validate manifest structure and required fields."""
        # Check required top-level fields
        for field in self.REQUIRED_FIELDS:
            if field not in self.data:
                raise PresetValidationError(f"Missing required field: {field}")

        # Validate schema version
        if self.data["schema_version"] != self.SCHEMA_VERSION:
            raise PresetValidationError(
                f"Unsupported schema version: {self.data['schema_version']} "
                f"(expected {self.SCHEMA_VERSION})"
            )

        for section in ("preset", "requires", "provides"):
            if not isinstance(self.data[section], dict):
                raise PresetValidationError(
                    f"Invalid {section}: expected a mapping"
                )

        # Validate preset metadata
        pack = self.data["preset"]
        # Check presence AND type: the format/version checks below feed these
        # values straight to ``re.fullmatch`` and ``packaging.Version``, both of
        # which raise a bare TypeError on a non-string. YAML makes that an easy
        # authoring slip -- unquoted ``version: 1.0`` parses as a float and
        # ``id: 2`` as an int -- and TypeError is not a PresetValidationError,
        # so it escapes every caller that already handles a malformed manifest
        # (see list_installed()'s "Corrupted preset" fallback, which catches
        # PresetValidationError only, making one bad preset exit ``specify
        # preset list`` with a raw traceback and hide the healthy ones).
        # Mirrors the sibling IntegrationDescriptor, which already type-checks
        # the same four fields.
        for field in ["id", "name", "version", "description"]:
            if field not in pack:
                raise PresetValidationError(f"Missing preset.{field}")
            if not isinstance(pack[field], str):
                raise PresetValidationError(
                    f"Invalid preset.{field}: expected a string, "
                    f"got {type(pack[field]).__name__}"
                )

        # Validate pack ID format
        if not re.fullmatch(r'[a-z0-9-]+', pack["id"]):
            raise PresetValidationError(
                f"Invalid preset ID '{pack['id']}': "
                "must be lowercase alphanumeric with hyphens only"
            )

        # Validate semantic version
        try:
            pkg_version.Version(pack["version"])
        except pkg_version.InvalidVersion:
            raise PresetValidationError(f"Invalid version: {pack['version']}")

        # Validate requires section
        requires = self.data["requires"]
        if "speckit_version" not in requires:
            raise PresetValidationError("Missing requires.speckit_version")
        # Presence alone is not enough: check_compatibility() feeds this value to
        # ``SpecifierSet(required)``, guarded only by ``except InvalidSpecifier``,
        # which a non-string escapes two different ways. A float/int/bool/None
        # raises TypeError from the constructor, while a list or dict is an
        # *iterable*, so SpecifierSet accepts it and the failure surfaces much
        # later as ``AttributeError: 'str' object has no attribute 'filter'`` from
        # inside .contains(). Neither is a PresetCompatibilityError, so both
        # bypass the CLI's "Compatibility Error" handler and exit 1 with a raw
        # traceback naming no field. An unquoted ``speckit_version: 1.0`` is an
        # easy YAML slip. Mirrors the sibling IntegrationDescriptor, which already
        # requires a non-empty string here.
        if (
            not isinstance(requires["speckit_version"], str)
            or not requires["speckit_version"].strip()
        ):
            raise PresetValidationError(
                "Invalid requires.speckit_version: expected a non-empty string, "
                f"got {type(requires['speckit_version']).__name__}"
            )

        # Validate the optional extension dependency list. A preset that
        # overrides commands calling into an extension is inert without it, and
        # until now the only place that could be said was the README -- see
        # issue #4231. Absent means "no dependencies", so every existing preset
        # stays valid.
        if "extensions" in requires:
            self._validate_requires_extensions(requires["extensions"])

        # Validate provides section
        provides = self.data["provides"]
        if "templates" not in provides:
            raise PresetValidationError(
                "Preset must provide at least one template"
            )

        # Validate templates. Guard the container and each entry's shape so a
        # malformed third-party preset.yml (e.g. ``templates: 5`` or
        # ``templates: [null]``) raises a clean PresetValidationError the
        # install handler already catches, instead of a raw TypeError
        # ('int'/'NoneType' object is not iterable) that escapes to an
        # unhandled traceback. Mirrors the sibling ExtensionManifest guards.
        #
        # Order matters: the container's TYPE is checked before its emptiness,
        # so a FALSY non-list (``templates: 0``/``false``/``null``/``''``/``{}``)
        # reports the accurate type error rather than the misleading "must
        # provide at least one template". An empty list still reports the
        # latter, since that genuinely is a list with no templates.
        templates = provides["templates"]
        if not isinstance(templates, list):
            raise PresetValidationError(
                "Invalid provides.templates: expected a list"
            )
        if not templates:
            raise PresetValidationError(
                "Preset must provide at least one template"
            )
        seen_name_types: set[tuple[str, str]] = set()
        for tmpl in templates:
            if not isinstance(tmpl, dict):
                raise PresetValidationError(
                    "Each template entry in 'provides.templates' must be a mapping"
                )
            if "type" not in tmpl or "name" not in tmpl or "file" not in tmpl:
                raise PresetValidationError(
                    "Template missing 'type', 'name', or 'file'"
                )

            # 'name' feeds re.match and 'file' feeds os.path.normpath below;
            # both raise a bare TypeError on a non-string, which is not a
            # PresetValidationError and so escapes the callers that handle a
            # malformed manifest. The sibling extension manifest already
            # rejects a non-string command 'file' via
            # relative_extension_path_violation().
            for field in ("type", "name", "file"):
                if not isinstance(tmpl[field], str):
                    raise PresetValidationError(
                        f"Invalid template {field}: expected a string, "
                        f"got {type(tmpl[field]).__name__}"
                    )

            if tmpl["type"] not in VALID_PRESET_TEMPLATE_TYPES:
                raise PresetValidationError(
                    f"Invalid template type '{tmpl['type']}': "
                    f"must be one of {sorted(VALID_PRESET_TEMPLATE_TYPES)}"
                )

            # PresetResolver._manifest_declared_template returns the first
            # 'provides.templates' entry matching a given (name, type) pair, so
            # a later duplicate would be silently unreachable while still being
            # counted by PresetManifest.templates. Reject at validation time
            # instead, mirroring the sibling fix for ExtensionManifest's
            # provides.templates/scripts (#4016).
            name_type = (tmpl["name"], tmpl["type"])
            if name_type in seen_name_types:
                raise PresetValidationError(
                    f"Duplicate template name '{tmpl['name']}' of type "
                    f"'{tmpl['type']}' in 'provides.templates'"
                )
            seen_name_types.add(name_type)

            # Validate file path safety: must be relative, no parent traversal
            file_path = tmpl["file"]
            normalized = os.path.normpath(file_path)
            if os.path.isabs(normalized) or normalized.startswith(".."):
                raise PresetValidationError(
                    f"Invalid template file path '{file_path}': "
                    "must be a relative path within the preset directory"
                )

            # Validate strategy field (optional, defaults to "replace")
            strategy = tmpl.get("strategy", "replace")
            if not isinstance(strategy, str):
                raise PresetValidationError(
                    f"Invalid strategy value: must be a string, "
                    f"got {type(strategy).__name__}"
                )
            strategy = strategy.lower()
            # Persist normalized value so downstream code sees lowercase
            if "strategy" in tmpl:
                tmpl["strategy"] = strategy
            if strategy not in VALID_PRESET_STRATEGIES:
                raise PresetValidationError(
                    f"Invalid strategy '{strategy}': "
                    f"must be one of {sorted(VALID_PRESET_STRATEGIES)}"
                )
            if tmpl["type"] == "script" and strategy not in VALID_SCRIPT_STRATEGIES:
                raise PresetValidationError(
                    f"Invalid strategy '{strategy}' for script: "
                    f"scripts only support {sorted(VALID_SCRIPT_STRATEGIES)}"
                )
            try:
                validate_section_selector(
                    strategy, tmpl.get("selector"), present="selector" in tmpl
                )
            except ValueError as exc:
                raise PresetValidationError(
                    f"Invalid template '{tmpl['name']}' in {self.path}: {exc}"
                ) from exc

            # Validate template name format
            if tmpl["type"] == "command":
                # Commands use dot notation (e.g. speckit.specify)
                if not re.match(r'^[a-z0-9.-]+$', tmpl["name"]):
                    raise PresetValidationError(
                        f"Invalid command name '{tmpl['name']}': "
                        "must be lowercase alphanumeric with hyphens and dots only"
                    )
            else:
                if not re.match(r'^[a-z0-9-]+$', tmpl["name"]):
                    raise PresetValidationError(
                        f"Invalid template name '{tmpl['name']}': "
                        "must be lowercase alphanumeric with hyphens only"
                    )

    @property
    def id(self) -> str:
        """Get preset ID."""
        return self.data["preset"]["id"]

    @property
    def name(self) -> str:
        """Get preset name."""
        return self.data["preset"]["name"]

    @property
    def version(self) -> str:
        """Get preset version."""
        return self.data["preset"]["version"]

    @property
    def description(self) -> str:
        """Get preset description."""
        return self.data["preset"]["description"]

    @property
    def author(self) -> str:
        """Get preset author."""
        return self.data["preset"].get("author", "")

    @staticmethod
    def _validate_requires_extensions(declared: Any) -> None:
        """Validate the optional ``requires.extensions`` list.

        Accepts either a bare extension id or a mapping carrying an optional
        version specifier and an optional ``required`` flag:

        .. code-block:: yaml

            requires:
              extensions:
                - speckit-inventory
                - id: other-ext
                  version: ">=1.2.0"
                  required: false

        Raises:
            PresetValidationError: If the list or any entry is malformed.
        """
        if not isinstance(declared, list):
            raise PresetValidationError(
                "Invalid requires.extensions: expected a list, "
                f"got {type(declared).__name__}"
            )

        for index, entry in enumerate(declared):
            label = f"requires.extensions[{index}]"

            if isinstance(entry, str):
                entry = {"id": entry}
            elif not isinstance(entry, dict):
                raise PresetValidationError(
                    f"Invalid {label}: expected a string or a mapping, "
                    f"got {type(entry).__name__}"
                )

            if "id" not in entry:
                raise PresetValidationError(f"Missing {label}.id")
            extension_id = entry["id"]
            if not isinstance(extension_id, str):
                raise PresetValidationError(
                    f"Invalid {label}.id: expected a string, "
                    f"got {type(extension_id).__name__}"
                )
            # Same id shape the extension loader enforces, so a dependency can
            # never name something that could not be installed in the first
            # place. fullmatch rather than match with an anchored pattern: `$`
            # also matches before a trailing newline, so "demo-ext\n" would
            # otherwise validate here while PresetResolver._is_safe_registry_id
            # (which uses fullmatch) rejects it, and the newline would land in
            # a suggested command.
            if not re.fullmatch(r'[a-z0-9-]+', extension_id):
                raise PresetValidationError(
                    f"Invalid {label}.id {extension_id!r}: "
                    "must be lowercase alphanumeric with hyphens only"
                )

            if "version" in entry:
                constraint = entry["version"]
                # Mirrors the requires.speckit_version reasoning: a non-string
                # escapes InvalidSpecifier two ways -- scalars raise TypeError
                # from the constructor, and a list/dict is iterable so it
                # constructs and only fails later inside .contains().
                if not isinstance(constraint, str) or not constraint.strip():
                    raise PresetValidationError(
                        f"Invalid {label}.version: expected a non-empty string, "
                        f"got {type(constraint).__name__}"
                    )
                try:
                    SpecifierSet(constraint)
                except InvalidSpecifier:
                    raise PresetValidationError(
                        f"Invalid {label}.version '{constraint}': "
                        "not a valid version specifier"
                    )

            if "required" in entry and not isinstance(entry["required"], bool):
                raise PresetValidationError(
                    f"Invalid {label}.required: expected a boolean, "
                    f"got {type(entry['required']).__name__}"
                )

    @property
    def requires_speckit_version(self) -> str:
        """Get required spec-kit version range."""
        return self.data["requires"]["speckit_version"]

    @property
    def requires_extensions(self) -> List[Dict[str, Any]]:
        """Get declared extension dependencies, normalized to mappings.

        Returns:
            One entry per dependency with ``id``, ``version`` (``None`` when
            unconstrained), and ``required`` (defaulting to ``True``). Empty
            when the manifest declares no dependencies.
        """
        declared = self.data["requires"].get("extensions")
        if not isinstance(declared, list):
            return []

        normalized: List[Dict[str, Any]] = []
        for entry in declared:
            if isinstance(entry, str):
                entry = {"id": entry}
            if not isinstance(entry, dict) or not isinstance(entry.get("id"), str):
                continue
            normalized.append(
                {
                    "id": entry["id"],
                    "version": entry.get("version"),
                    "required": entry.get("required", True),
                }
            )
        return normalized

    @property
    def templates(self) -> List[Dict[str, Any]]:
        """Get list of provided templates."""
        return self.data["provides"]["templates"]

    @property
    def tags(self) -> List[str]:
        """Get preset tags."""
        return self.data.get("tags", [])

    def get_hash(self) -> str:
        """Calculate SHA256 hash of manifest file."""
        h = hashlib.sha256()
        with open(self.path, 'rb') as f:
            for chunk in iter(lambda: f.read(8192), b""):
                h.update(chunk)
        return f"sha256:{h.hexdigest()}"


===== ARQUIVO: src/specify_cli/presets/_registry.py =====
"""Installed preset registry (private implementation)."""

import copy
import json
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, List, Optional

from ..extensions import normalize_priority


class PresetRegistry:
    """Manages the registry of installed presets."""

    REGISTRY_FILE = ".registry"
    SCHEMA_VERSION = "1.0"

    def __init__(self, packs_dir: Path):
        """Initialize registry.

        Args:
            packs_dir: Path to .specify/presets/ directory
        """
        self.packs_dir = packs_dir
        self.registry_path = packs_dir / self.REGISTRY_FILE
        self.data = self._load()

    def _load(self) -> dict:
        """Load registry from disk."""
        if not self.registry_path.exists():
            return {
                "schema_version": self.SCHEMA_VERSION,
                "presets": {}
            }

        try:
            with open(self.registry_path, 'r', encoding='utf-8') as f:
                data = json.load(f)
            # Validate loaded data is a dict (handles corrupted registry files)
            if not isinstance(data, dict):
                return {
                    "schema_version": self.SCHEMA_VERSION,
                    "presets": {}
                }
            # Normalize presets field (handles corrupted presets value)
            if not isinstance(data.get("presets"), dict):
                data["presets"] = {}
            return data
        except (json.JSONDecodeError, UnicodeDecodeError, FileNotFoundError):
            # Corrupted or missing registry, start fresh. A registry whose
            # bytes cannot be decoded as UTF-8 is the same corruption class
            # as malformed JSON — only the exception type differs. OSError is
            # deliberately not caught: the data may be intact on disk, and
            # starting fresh would let a later _save() wipe it.
            return {
                "schema_version": self.SCHEMA_VERSION,
                "presets": {}
            }

    def _save(self):
        """Save registry to disk."""
        from ..integrations._file_changes import after_file_change, before_file_change

        before_file_change(self.registry_path)
        self.packs_dir.mkdir(parents=True, exist_ok=True)
        with open(self.registry_path, 'w', encoding='utf-8') as f:
            json.dump(self.data, f, indent=2)
        after_file_change(self.registry_path)

    def add(self, pack_id: str, metadata: dict):
        """Add preset to registry.

        Args:
            pack_id: Preset ID
            metadata: Pack metadata (version, source, etc.)
        """
        self.data["presets"][pack_id] = {
            **copy.deepcopy(metadata),
            "installed_at": datetime.now(timezone.utc).isoformat()
        }
        self._save()

    def remove(self, pack_id: str):
        """Remove preset from registry.

        Args:
            pack_id: Preset ID
        """
        packs = self.data.get("presets")
        if not isinstance(packs, dict):
            return
        if pack_id in packs:
            del packs[pack_id]
            self._save()

    def update(self, pack_id: str, updates: dict):
        """Update preset metadata in registry.

        Merges the provided updates with the existing entry, preserving any
        fields not specified. The installed_at timestamp is always preserved
        from the original entry.

        Args:
            pack_id: Preset ID
            updates: Partial metadata to merge into existing metadata

        Raises:
            KeyError: If preset is not installed
        """
        packs = self.data.get("presets")
        if not isinstance(packs, dict) or pack_id not in packs:
            raise KeyError(f"Preset '{pack_id}' not found in registry")
        existing = packs[pack_id]
        # Handle corrupted registry entries (e.g., string/list instead of dict)
        if not isinstance(existing, dict):
            existing = {}
        # Merge: existing fields preserved, new fields override (deep copy to prevent caller mutation)
        merged = {**existing, **copy.deepcopy(updates)}
        # Always preserve original installed_at based on key existence, not truthiness,
        # to handle cases where the field exists but may be falsy (legacy/corruption)
        if "installed_at" in existing:
            merged["installed_at"] = existing["installed_at"]
        else:
            # If not present in existing, explicitly remove from merged if caller provided it
            merged.pop("installed_at", None)
        packs[pack_id] = merged
        self._save()

    def restore(self, pack_id: str, metadata: dict):
        """Restore preset metadata to registry without modifying timestamps.

        Use this method for rollback scenarios where you have a complete backup
        of the registry entry (including installed_at) and want to restore it
        exactly as it was.

        Args:
            pack_id: Preset ID
            metadata: Complete preset metadata including installed_at

        Raises:
            ValueError: If metadata is None or not a dict
        """
        if metadata is None or not isinstance(metadata, dict):
            raise ValueError(f"Cannot restore '{pack_id}': metadata must be a dict")
        # Ensure presets dict exists (handle corrupted registry)
        if not isinstance(self.data.get("presets"), dict):
            self.data["presets"] = {}
        self.data["presets"][pack_id] = copy.deepcopy(metadata)
        self._save()

    def get(self, pack_id: str) -> Optional[dict]:
        """Get preset metadata from registry.

        Returns a deep copy to prevent callers from accidentally mutating
        nested internal registry state without going through the write path.

        Args:
            pack_id: Preset ID

        Returns:
            Deep copy of preset metadata, or None if not found or corrupted
        """
        packs = self.data.get("presets")
        if not isinstance(packs, dict):
            return None
        entry = packs.get(pack_id)
        # Return None for missing or corrupted (non-dict) entries
        if entry is None or not isinstance(entry, dict):
            return None
        return copy.deepcopy(entry)

    def list(self) -> Dict[str, dict]:
        """Get all installed presets with valid metadata.

        Returns a deep copy of presets with dict metadata only.
        Corrupted entries (non-dict values) are filtered out.

        Returns:
            Dictionary of pack_id -> metadata (deep copies), empty dict if corrupted
        """
        packs = self.data.get("presets", {}) or {}
        if not isinstance(packs, dict):
            return {}
        # Filter to only valid dict entries to match type contract
        return {
            pack_id: copy.deepcopy(meta)
            for pack_id, meta in packs.items()
            if isinstance(meta, dict)
        }

    def keys(self) -> set:
        """Get all preset IDs including corrupted entries.

        Lightweight method that returns IDs without deep-copying metadata.
        Use this when you only need to check which presets are tracked.

        Returns:
            Set of preset IDs (includes corrupted entries)
        """
        packs = self.data.get("presets", {}) or {}
        if not isinstance(packs, dict):
            return set()
        return set(packs.keys())

    def list_by_priority(self, include_disabled: bool = False) -> List[tuple]:
        """Get all installed presets sorted by priority.

        Lower priority number = higher precedence (checked first).
        Presets with equal priority are sorted alphabetically by ID
        for deterministic ordering.

        Args:
            include_disabled: If True, include disabled presets. Default False.

        Returns:
            List of (pack_id, metadata_copy) tuples sorted by priority.
            Metadata is deep-copied to prevent accidental mutation.
        """
        packs = self.data.get("presets", {}) or {}
        if not isinstance(packs, dict):
            packs = {}
        sortable_packs = []
        for pack_id, meta in packs.items():
            if not isinstance(meta, dict):
                continue
            # Skip disabled presets unless explicitly requested
            if not include_disabled and not meta.get("enabled", True):
                continue
            metadata_copy = copy.deepcopy(meta)
            metadata_copy["priority"] = normalize_priority(metadata_copy.get("priority", 10))
            sortable_packs.append((pack_id, metadata_copy))
        return sorted(
            sortable_packs,
            key=lambda item: (item[1]["priority"], item[0]),
        )

    def is_installed(self, pack_id: str) -> bool:
        """Check if preset is installed.

        Args:
            pack_id: Preset ID

        Returns:
            True if pack is installed, False if not or registry corrupted
        """
        packs = self.data.get("presets")
        if not isinstance(packs, dict):
            return False
        return pack_id in packs


===== ARQUIVO: src/specify_cli/presets/_resolver.py =====
"""Layered preset and extension resolution (private implementation)."""

import re
from pathlib import Path
from typing import Any, Dict, List, Optional

import yaml

from .._utils import dump_frontmatter
from ..extensions import ExtensionRegistry, normalize_priority
from ..markdown_sections import SectionReplacementError, replace_section
from ._manifest import (
    VALID_PRESET_STRATEGIES,
    PresetManifest,
    PresetSectionValidationError,
    PresetValidationError,
)
from ._registry import PresetRegistry


def _is_frontmatter_fence(line: str) -> bool:
    """Return whether ``line`` is a frontmatter delimiter (``---`` on its own line).

    Trailing whitespace is tolerated, as in ``CommandRegistrar.parse_frontmatter``.
    Leading whitespace is not: an indented ``---`` can be scalar content.
    """
    return line.rstrip() == "---"


class PresetResolver:
    """Resolves template names to file paths using a priority stack.

    Resolution order:
    1. .specify/templates/overrides/          - Project-local overrides
    2. .specify/presets/<preset-id>/          - Installed presets
    3. .specify/extensions/<ext-id>/templates/ - Extension-provided templates
    4. .specify/templates/                    - Core templates (shipped with Spec Kit)
    """

    def __init__(self, project_root: Path):
        """Initialize preset resolver.

        Args:
            project_root: Path to project root directory
        """
        self.project_root = project_root
        self.templates_dir = project_root / ".specify" / "templates"
        self.presets_dir = project_root / ".specify" / "presets"
        self.overrides_dir = self.templates_dir / "overrides"
        self.extensions_dir = project_root / ".specify" / "extensions"
        self._manifest_cache: Dict[str, Optional["PresetManifest"]] = {}

    def _get_manifest(self, pack_dir: Path) -> Optional["PresetManifest"]:
        """Get a cached preset manifest, parsing it on first access."""
        key = str(pack_dir)
        if key not in self._manifest_cache:
            manifest_path = pack_dir / "preset.yml"
            if manifest_path.exists():
                try:
                    self._manifest_cache[key] = PresetManifest(manifest_path)
                except PresetSectionValidationError:
                    raise
                except PresetValidationError:
                    self._manifest_cache[key] = None
            else:
                self._manifest_cache[key] = None
        return self._manifest_cache[key]

    @staticmethod
    def _is_safe_registry_id(value: object) -> bool:
        return isinstance(value, str) and re.fullmatch(r"[a-z0-9-]+", value) is not None

    def _get_all_presets_by_priority(self) -> List[tuple[str, dict]]:
        registry = PresetRegistry(self.presets_dir)
        return [
            (pack_id, metadata)
            for pack_id, metadata in registry.list_by_priority()
            if self._is_safe_registry_id(pack_id)
        ]

    def _manifest_declared_template(
        self, pack_dir: Path, template_name: str, template_type: str
    ) -> tuple[dict | None, Path | None]:
        """Resolve a preset's manifest-declared template entry and usable file.

        Returns ``(entry, candidate)``:
        - ``entry`` is the matching ``provides.templates`` mapping, or ``None`` if
          the manifest is absent or does not list this ``(name, type)``.
        - ``candidate`` is the declared ``file:`` resolved under ``pack_dir`` IFF
          it is a regular file (``is_file()``); ``None`` otherwise — a missing,
          empty, or non-file (e.g. directory) declaration yields ``(entry, None)``.

        The manifest is authoritative: when it declares a template (``entry`` is
        not ``None``) but the file is unusable (``candidate`` is ``None``),
        callers must NOT fall back to the convention lookup — that would mask a
        typo or pick up an undeclared file. Shared by ``resolve()`` and
        ``collect_all_layers()`` so their manifest-first resolution cannot
        silently diverge again (the divergence this fix addressed).
        """
        manifest = self._get_manifest(pack_dir)
        if not manifest:
            return None, None
        for tmpl in manifest.templates:
            if tmpl.get("name") == template_name and tmpl.get("type") == template_type:
                file_path = tmpl.get("file")
                if file_path:
                    manifest_candidate = pack_dir / file_path
                    return tmpl, (
                        manifest_candidate if manifest_candidate.is_file() else None
                    )
                return tmpl, None
        return None, None

    def _extension_manifest_declared_template(
        self, ext_dir: Path, template_name: str, template_type: str
    ) -> tuple[dict | None, Path | None]:
        """Resolve an extension's manifest-declared command/template/script entry and usable file.

        Mirrors ``_manifest_declared_template`` (for presets): returns ``(entry, candidate)``
        where ``entry`` is the matching ``provides.<type>`` mapping, or ``None`` if the
        extension has no (valid) manifest or doesn't declare this ``(name, type)``.
        ``candidate`` is the declared ``file:`` resolved under ``ext_dir`` IFF it is a
        regular file that stays within ``ext_dir`` (guards against path traversal via a
        malformed manifest, mirroring ``resolve_extension_command_via_manifest``);
        ``None`` otherwise.

        The manifest is authoritative: when ``entry`` is not ``None`` but ``candidate`` is
        ``None``, callers must NOT fall back to convention-based lookup — that would mask
        a typo or pick up an undeclared file. Shared by ``resolve()`` and
        ``collect_all_layers()`` so their manifest-first resolution cannot silently
        diverge (the divergence flagged in review on #4012).
        """
        if template_type not in ("command", "template", "script"):
            return None, None
        ext_manifest_path = ext_dir / "extension.yml"
        if not ext_manifest_path.exists():
            return None, None
        from ..extensions import ExtensionManifest
        from ..extensions import ValidationError as ExtValidationError

        try:
            ext_manifest = ExtensionManifest(ext_manifest_path)
        except (ExtValidationError, yaml.YAMLError, OSError, TypeError, AttributeError):
            return None, None
        if template_type == "command":
            entries = ext_manifest.commands
        elif template_type == "template":
            entries = ext_manifest.templates
        else:
            entries = ext_manifest.scripts
        for entry in entries:
            if entry.get("name") != template_name:
                continue
            file_rel = entry.get("file")
            if not file_rel:
                return entry, None
            rel_path = Path(file_rel)
            if rel_path.is_absolute():
                return entry, None
            candidate = ext_dir / rel_path
            try:
                # Resolve only for the containment check, not for the
                # returned path -- resolving the returned path would follow
                # symlinks in ext_dir's ancestors (e.g. a symlinked tmp dir
                # on macOS) and diverge from the unresolved paths convention
                # lookup returns for the same directory.
                candidate.resolve().relative_to(ext_dir.resolve())  # raises ValueError if outside
            except (OSError, ValueError):
                return entry, None
            return entry, (candidate if candidate.is_file() else None)
        return None, None

    def _get_all_extensions_by_priority(self) -> list[tuple[int, str, dict | None]]:
        """Build unified list of registered and unregistered extensions sorted by priority.

        Registered extensions use their stored priority; unregistered directories
        get implicit priority=10. Results are sorted by (priority, ext_id) for
        deterministic ordering.

        Returns:
            List of (priority, ext_id, metadata_or_none) tuples sorted by priority.
        """
        if not self.extensions_dir.exists():
            return []

        registry = ExtensionRegistry(self.extensions_dir)
        # Fail closed on a corrupt registry. ExtensionRegistry._load() recovers
        # by normalizing an unreadable registry to an empty mapping, which would
        # otherwise cause the directory scan below to admit every on-disk
        # directory as an unregistered, enabled extension — a fail-open path
        # that could supply constitution content from an invalid registry state.
        if registry.is_corrupt():
            raise PresetValidationError(
                f"Invalid extension registry {registry.registry_path}: "
                "refusing to enumerate extensions"
            )
        # Use keys() to track ALL extensions (including corrupted entries) without deep copy
        # This prevents corrupted entries from being picked up as "unregistered" dirs
        registered_extension_ids = registry.keys()

        # Get all registered extensions including disabled; we filter disabled manually below
        all_registered = registry.list_by_priority(include_disabled=True)

        all_extensions: list[tuple[int, str, dict | None]] = []

        # Only include enabled extensions in the result
        for ext_id, metadata in all_registered:
            if not self._is_safe_registry_id(ext_id):
                continue
            # Skip disabled extensions
            if not metadata.get("enabled", True):
                continue
            priority = normalize_priority(metadata.get("priority") if metadata else None)
            all_extensions.append((priority, ext_id, metadata))

        # Add unregistered directories with implicit priority=10
        for ext_dir in self.extensions_dir.iterdir():
            if not ext_dir.is_dir() or not self._is_safe_registry_id(ext_dir.name):
                continue
            if ext_dir.name not in registered_extension_ids:
                all_extensions.append((10, ext_dir.name, None))

        # Sort by (priority, ext_id) for deterministic ordering
        all_extensions.sort(key=lambda x: (x[0], x[1]))
        return all_extensions

    @staticmethod
    def _core_stem(template_name: str) -> Optional[str]:
        """Extract the stem for core command lookup.

        Commands use dot notation (e.g. ``speckit.specify``), but core
        command files are named by stem (e.g. ``specify.md``).  Returns
        the stem if *template_name* follows the ``speckit.<stem>`` pattern,
        or ``None`` otherwise.
        """
        if template_name.startswith("speckit."):
            return template_name[len("speckit."):]
        return None

    def resolve(
        self,
        template_name: str,
        template_type: str = "template",
        skip_presets: bool = False,
    ) -> Optional[Path]:
        """Resolve a template name to its file path.

        Walks the priority stack and returns the first match.

        Args:
            template_name: Template name (e.g., "spec-template")
            template_type: Template type ("template", "command", or "script")
            skip_presets: When True, skip tier 2 (installed presets). Use
                resolve_core() as the preferred caller-facing API for this.

        Returns:
            Path to the resolved template file, or None if not found
        """
        # Determine subdirectory based on template type
        if template_type == "template":
            subdirs = ["templates", ""]
        elif template_type == "command":
            subdirs = ["commands"]
        elif template_type == "script":
            subdirs = ["scripts"]
        else:
            subdirs = [""]

        # Determine file extension based on template type
        ext = ".md"
        if template_type == "script":
            ext = ".sh"  # scripts use .sh; callers can also check .ps1

        # Priority 1: Project-local overrides
        if template_type == "script":
            override = self.overrides_dir / "scripts" / f"{template_name}{ext}"
        else:
            override = self.overrides_dir / f"{template_name}{ext}"
        if override.exists():
            return override

        # Priority 2: Installed presets (sorted by priority — lower number wins)
        if not skip_presets and self.presets_dir.exists():
            for pack_id, _metadata in self._get_all_presets_by_priority():
                pack_dir = self.presets_dir / pack_id
                # The preset manifest is authoritative: if it declares this
                # template with an explicit ``file:``, resolve to that path —
                # and do NOT fall back to convention when it's missing, to
                # avoid masking typos or picking up an undeclared file. Only
                # when the manifest is absent or doesn't list this template do
                # we use the convention-based subdir lookup. Mirrors
                # collect_all_layers()/resolve_content() so resolve() and
                # resolve_with_source() agree with them instead of returning
                # the core template (or a stray convention file).
                entry, manifest_candidate = self._manifest_declared_template(
                    pack_dir, template_name, template_type
                )
                if manifest_candidate is not None:
                    return manifest_candidate
                if entry is not None:
                    # Manifest declares this template but the file is missing,
                    # non-file (e.g. a directory), or an empty/falsey ``file``
                    # value. The manifest is authoritative, so skip this pack's
                    # convention fallback rather than mask a typo — mirrors
                    # collect_all_layers().
                    continue
                for subdir in subdirs:
                    if subdir:
                        candidate = pack_dir / subdir / f"{template_name}{ext}"
                    else:
                        candidate = pack_dir / f"{template_name}{ext}"
                    if candidate.exists():
                        return candidate

        # Priority 3: Extension-provided templates (sorted by priority — lower number wins)
        for _priority, ext_id, _metadata in self._get_all_extensions_by_priority():
            ext_dir = self.extensions_dir / ext_id
            if not ext_dir.is_dir():
                continue
            # The extension manifest is authoritative, same as preset manifests
            # above: check it before convention-based lookup so a declared entry
            # at a non-conventional path wins over a stale conventional file.
            entry, manifest_candidate = self._extension_manifest_declared_template(
                ext_dir, template_name, template_type
            )
            if manifest_candidate is not None:
                return manifest_candidate
            if entry is not None:
                continue
            for subdir in subdirs:
                if subdir:
                    candidate = ext_dir / subdir / f"{template_name}{ext}"
                else:
                    candidate = ext_dir / f"{template_name}{ext}"
                if candidate.exists():
                    return candidate

        # Priority 4: Core templates
        if template_type == "template":
            core = self.templates_dir / f"{template_name}.md"
            if core.exists():
                return core
        elif template_type == "command":
            core = self.templates_dir / "commands" / f"{template_name}.md"
            if core.exists():
                return core
            # Fallback: speckit.<stem> → <stem>.md
            stem = self._core_stem(template_name)
            if stem:
                core = self.templates_dir / "commands" / f"{stem}.md"
                if core.exists():
                    return core
        elif template_type == "script":
            core = self.templates_dir / "scripts" / f"{template_name}{ext}"
            if core.exists():
                return core

        # Priority 5: Bundled core_pack (wheel install) or repo-root templates
        # (source-checkout / editable install).  This is the canonical home for
        # speckit's built-in command/template files and must always be checked
        # so that strategy:wrap presets can locate {CORE_TEMPLATE}.
        from specify_cli import (  # local import to avoid cycles
            _locate_core_pack,
            _repo_root,
        )
        _core_pack = _locate_core_pack()
        if _core_pack is not None:
            # Wheel install path
            if template_type == "template":
                candidate = _core_pack / "templates" / f"{template_name}.md"
            elif template_type == "command":
                candidate = _core_pack / "commands" / f"{template_name}.md"
                if not candidate.exists():
                    stem = self._core_stem(template_name)
                    if stem:
                        candidate = _core_pack / "commands" / f"{stem}.md"
            elif template_type == "script":
                candidate = _core_pack / "scripts" / f"{template_name}{ext}"
            else:
                candidate = _core_pack / f"{template_name}.md"
            if candidate.exists():
                return candidate
        else:
            # Source-checkout / editable install: templates live at repo root
            repo_root = _repo_root()
            if template_type == "template":
                candidate = repo_root / "templates" / f"{template_name}.md"
            elif template_type == "command":
                candidate = repo_root / "templates" / "commands" / f"{template_name}.md"
                if not candidate.exists():
                    stem = self._core_stem(template_name)
                    if stem:
                        candidate = repo_root / "templates" / "commands" / f"{stem}.md"
            elif template_type == "script":
                candidate = repo_root / "scripts" / f"{template_name}{ext}"
            else:
                candidate = repo_root / f"{template_name}.md"
            if candidate.exists():
                return candidate

        return None

    def resolve_core(
        self,
        template_name: str,
        template_type: str = "template",
    ) -> Optional[Path]:
        """Resolve while skipping installed presets (tier 2).

        Searches tiers 1, 3, 4, and 5 (bundled core_pack / repo-root fallback).
        Use when resolving {CORE_TEMPLATE} to guarantee the result is actual
        base content, never another preset's wrap output.
        """
        return self.resolve(template_name, template_type, skip_presets=True)

    def resolve_extension_command_via_manifest(self, cmd_name: str) -> Optional[Path]:
        """Resolve an extension command by consulting installed extension manifests.

        Walks installed extension directories in priority order, loads each
        extension.yml via ExtensionManifest, and looks up the command by its
        declared name to find the actual file path.  This is necessary because
        the manifest's ``provides.commands[].file`` field is authoritative and
        may differ from the command name
        (e.g. ``speckit.selftest.extension`` → ``commands/selftest.md``).

        Returns None if no manifest maps the given command name, so the caller
        can fall back to the name-based lookup.
        """
        if not self.extensions_dir.exists():
            return None

        from ..extensions import ExtensionManifest, ValidationError

        for _priority, ext_id, _metadata in self._get_all_extensions_by_priority():
            ext_dir = self.extensions_dir / ext_id
            manifest_path = ext_dir / "extension.yml"
            if not manifest_path.is_file():
                continue
            try:
                manifest = ExtensionManifest(manifest_path)
            except (ValidationError, OSError, TypeError, AttributeError):
                continue
            for cmd_info in manifest.commands:
                if cmd_info.get("name") != cmd_name:
                    continue
                file_rel = cmd_info.get("file")
                if not file_rel:
                    continue
                # Mirror the containment check in ExtensionManager to guard against
                # path traversal via a malformed manifest (e.g. file: ../../AGENTS.md).
                cmd_path = Path(file_rel)
                if cmd_path.is_absolute():
                    continue
                try:
                    ext_root = ext_dir.resolve()
                    candidate = (ext_root / cmd_path).resolve()
                    candidate.relative_to(ext_root)  # raises ValueError if outside
                except (OSError, ValueError):
                    continue
                if candidate.is_file():
                    return candidate
        return None

    def resolve_with_source(
        self,
        template_name: str,
        template_type: str = "template",
    ) -> Optional[Dict[str, str]]:
        """Resolve a template name and return source attribution.

        Args:
            template_name: Template name (e.g., "spec-template")
            template_type: Template type ("template", "command", or "script")

        Returns:
            Dictionary with 'path' and 'source' keys, or None if not found
        """
        # Delegate to resolve() for the actual lookup, then determine source
        resolved = self.resolve(template_name, template_type)
        if resolved is None:
            return None

        resolved_str = str(resolved)

        # Determine source attribution
        if resolved.is_relative_to(self.overrides_dir):
            return {"path": resolved_str, "source": "project override"}

        if str(self.presets_dir) in resolved_str and self.presets_dir.exists():
            for pack_id, metadata in self._get_all_presets_by_priority():
                pack_dir = self.presets_dir / pack_id
                try:
                    resolved.relative_to(pack_dir)
                    version = metadata.get("version", "?")
                    return {
                        "path": resolved_str,
                        "source": f"{pack_id} v{version}",
                    }
                except ValueError:
                    continue

        for _priority, ext_id, ext_meta in self._get_all_extensions_by_priority():
            ext_dir = self.extensions_dir / ext_id
            if not ext_dir.is_dir():
                continue
            try:
                resolved.relative_to(ext_dir)
                if ext_meta:
                    version = ext_meta.get("version", "?")
                    return {
                        "path": resolved_str,
                        "source": f"extension:{ext_id} v{version}",
                    }
                else:
                    return {
                        "path": resolved_str,
                        "source": f"extension:{ext_id} (unregistered)",
                    }
            except ValueError:
                continue

        return {"path": resolved_str, "source": "core"}

    def collect_all_layers(
        self,
        template_name: str,
        template_type: str = "template",
    ) -> List[Dict[str, Any]]:
        """Collect all layers in the priority stack for a template.

        Returns layers from highest priority (checked first) to lowest priority.
        Each layer is a dict with 'path', 'source', and 'strategy' keys.
        Preset layers also include 'preset_id'.

        Args:
            template_name: Template name (e.g., "spec-template")
            template_type: Template type ("template", "command", or "script")

        Returns:
            List of layer dicts ordered highest-to-lowest priority.
        """
        if template_type == "template":
            subdirs = ["templates", ""]
        elif template_type == "command":
            subdirs = ["commands"]
        elif template_type == "script":
            subdirs = ["scripts"]
        else:
            subdirs = [""]

        ext = ".md"
        if template_type == "script":
            ext = ".sh"

        layers: List[Dict[str, Any]] = []

        def _find_in_subdirs(base_dir: Path) -> Optional[Path]:
            for subdir in subdirs:
                if subdir:
                    candidate = base_dir / subdir / f"{template_name}{ext}"
                else:
                    candidate = base_dir / f"{template_name}{ext}"
                if candidate.exists():
                    return candidate
            return None

        # Priority 1: Project-local overrides (always "replace" strategy)
        if template_type == "script":
            override = self.overrides_dir / "scripts" / f"{template_name}{ext}"
        else:
            override = self.overrides_dir / f"{template_name}{ext}"
        if override.exists():
            layers.append({
                "path": override,
                "source": "project override",
                "strategy": "replace",
            })

        # Priority 2: Installed presets (sorted by priority — lower number = higher precedence)
        if self.presets_dir.exists():
            for pack_id, metadata in self._get_all_presets_by_priority():
                pack_dir = self.presets_dir / pack_id
                # Read strategy and manifest file path from preset manifest
                strategy = "replace"
                manifest_has_strategy = False
                try:
                    entry, manifest_candidate = self._manifest_declared_template(
                        pack_dir, template_name, template_type
                    )
                except PresetSectionValidationError:
                    if any(layer["strategy"] == "replace" for layer in layers):
                        continue
                    raise
                if entry is not None:
                    strategy = entry.get("strategy", "replace")
                    manifest_has_strategy = "strategy" in entry
                # Use the manifest's declared file when it's a usable regular file;
                # only fall back to convention-based lookup when the manifest
                # doesn't list this template at all, so preset.yml stays
                # authoritative (a declared-but-unusable file skips convention —
                # parity with resolve()).
                candidate = None
                if manifest_candidate is not None:
                    candidate = manifest_candidate
                elif entry is None:
                    candidate = _find_in_subdirs(pack_dir)
                if candidate:
                    # Legacy fallback: if manifest doesn't explicitly declare a
                    # strategy, check the command file's frontmatter for any valid
                    # strategy. Skip when the manifest entry includes strategy key
                    # (even if it's "replace") to avoid overriding explicit declarations.
                    if not manifest_has_strategy and strategy == "replace" and template_type == "command":
                        try:
                            cmd_content = candidate.read_text(encoding="utf-8")
                            lines = cmd_content.splitlines(keepends=True)
                            if lines and _is_frontmatter_fence(
                                lines[0].removeprefix("\ufeff")
                            ):
                                fence_end = -1
                                for fi, fline in enumerate(lines[1:], start=1):
                                    if _is_frontmatter_fence(fline):
                                        fence_end = fi
                                        break
                                if fence_end > 0:
                                    fm_text = "".join(lines[1:fence_end])
                                    fm_data = yaml.safe_load(fm_text)
                                    if isinstance(fm_data, dict):
                                        fm_strategy = fm_data.get("strategy")
                                        if isinstance(fm_strategy, str) and fm_strategy.lower() == "replace-section":
                                            raise PresetSectionValidationError(
                                                f"Declare replace-section and selector in {pack_dir / 'preset.yml'}, "
                                                "not command frontmatter"
                                            )
                                        if isinstance(fm_strategy, str) and fm_strategy.lower() in VALID_PRESET_STRATEGIES:
                                            strategy = fm_strategy.lower()
                        except PresetSectionValidationError:
                            if any(layer["strategy"] == "replace" for layer in layers):
                                continue
                            raise
                        except (UnicodeDecodeError, yaml.YAMLError, OSError):
                            # Best-effort legacy frontmatter parsing: keep default
                            # strategy ("replace") when content is unreadable/invalid.
                            pass
                    version = metadata.get("version", "?") if metadata else "?"
                    layers.append({
                        "path": candidate,
                        "source": f"{pack_id} v{version}",
                        "strategy": strategy,
                        "preset_id": pack_id,
                        **({"selector": entry["selector"]}
                           if strategy == "replace-section" and entry else {}),
                    })

        # Priority 3: Extension-provided templates (always "replace")
        for _priority, ext_id, ext_meta in self._get_all_extensions_by_priority():
            ext_dir = self.extensions_dir / ext_id
            if not ext_dir.is_dir():
                continue
            # The extension manifest is authoritative, same as preset manifests
            # above: check it before convention-based lookup so a declared entry
            # at a non-conventional path wins over a stale conventional file, and
            # a declared-but-missing file isn't silently masked by convention.
            entry, candidate = self._extension_manifest_declared_template(
                ext_dir, template_name, template_type
            )
            if entry is None:
                candidate = _find_in_subdirs(ext_dir)
            if candidate:
                if ext_meta:
                    version = ext_meta.get("version", "?")
                    source = f"extension:{ext_id} v{version}"
                else:
                    source = f"extension:{ext_id} (unregistered)"
                layers.append({
                    "path": candidate,
                    "source": source,
                    "strategy": "replace",
                    "extension_id": ext_id,
                    "extension_dir": ext_dir,
                })

        # Priority 4: Core templates (always "replace")
        core = None
        if template_type == "template":
            c = self.templates_dir / f"{template_name}.md"
            if c.exists():
                core = c
        elif template_type == "command":
            c = self.templates_dir / "commands" / f"{template_name}.md"
            if c.exists():
                core = c
            else:
                # Fallback: speckit.<stem> → <stem>.md
                stem = self._core_stem(template_name)
                if stem:
                    c = self.templates_dir / "commands" / f"{stem}.md"
                    if c.exists():
                        core = c
        elif template_type == "script":
            c = self.templates_dir / "scripts" / f"{template_name}{ext}"
            if c.exists():
                core = c
        if core:
            layers.append({
                "path": core,
                "source": "core",
                "strategy": "replace",
            })
        else:
            # Priority 5: Bundled core_pack (wheel install) or repo-root
            # templates (source-checkout), matching resolve()'s tier-5 fallback.
            bundled = self._find_bundled_core(template_name, template_type, ext)
            if bundled:
                layers.append({
                    "path": bundled,
                    "source": "core (bundled)",
                    "strategy": "replace",
                })

        return layers

    def _find_bundled_core(
        self,
        template_name: str,
        template_type: str,
        ext: str,
    ) -> Optional[Path]:
        """Find a core template from the bundled pack or source checkout.

        Mirrors the tier-5 fallback logic in ``resolve()`` so that
        ``collect_all_layers()`` can locate base layers even when
        ``.specify/templates/`` doesn't contain the core file.
        """
        try:
            from specify_cli import _locate_core_pack, _repo_root
        except ImportError:
            return None

        stem = self._core_stem(template_name)
        names = [template_name]
        if stem and stem != template_name:
            names.append(stem)

        core_pack = _locate_core_pack()
        if core_pack is not None:
            for name in names:
                if template_type == "template":
                    c = core_pack / "templates" / f"{name}.md"
                elif template_type == "command":
                    c = core_pack / "commands" / f"{name}.md"
                elif template_type == "script":
                    c = core_pack / "scripts" / f"{name}{ext}"
                else:
                    c = core_pack / f"{name}.md"
                if c.exists():
                    return c
        else:
            repo_root = _repo_root()
            for name in names:
                if template_type == "template":
                    c = repo_root / "templates" / f"{name}.md"
                elif template_type == "command":
                    c = repo_root / "templates" / "commands" / f"{name}.md"
                elif template_type == "script":
                    c = repo_root / "scripts" / f"{name}{ext}"
                else:
                    c = repo_root / f"{name}.md"
                if c.exists():
                    return c
        return None

    def resolve_content(
        self,
        template_name: str,
        template_type: str = "template",
    ) -> Optional[str]:
        """Resolve a template name and return composed content.

        Walks the priority stack and composes content using strategies:
        - replace (default): highest-priority content wins entirely
        - prepend: content is placed before lower-priority content
        - append: content is placed after lower-priority content
        - wrap: content contains {CORE_TEMPLATE} placeholder replaced
                with lower-priority content (or $CORE_SCRIPT for scripts)

        Composition is recursive — multiple composing presets chain.

        Args:
            template_name: Template name (e.g., "spec-template")
            template_type: Template type ("template", "command", or "script")

        Returns:
            Composed content string, or None if not found
        """
        layers = self.collect_all_layers(template_name, template_type)
        if not layers:
            return None

        section_composition = False
        for layer in layers:
            if layer["strategy"] == "replace":
                break
            section_composition |= layer["strategy"] == "replace-section"

        def _read_layer_content(layer: Dict[str, Any]) -> Optional[str]:
            """Read a layer's raw text, rewriting extension-relative subdir
            references (agents/, knowledge-base/, etc.) to their installed
            location when the layer is extension-provided (#2101).

            Extension layers are always inserted with strategy "replace"
            (see collect_all_layers), so a layer only ever needs this
            rewrite when it wins outright above or serves as the
            composition base below — never as a mid-stack composing
            (append/prepend/wrap) layer.

            Returns None when the layer cannot be read or decoded:
            collect_all_layers deliberately keeps a non-UTF-8 legacy layer
            (with its "replace" default) so unrelated commands still
            resolve, so the same tolerance must apply here — the documented
            contract is "Composed content string, or None if not found",
            not a raw UnicodeDecodeError at composition time.
            """
            try:
                text = (
                    layer["path"].read_bytes().decode("utf-8") if section_composition
                    else layer["path"].read_text(encoding="utf-8")
                )
            except (OSError, UnicodeDecodeError) as exc:
                if section_composition:
                    raise PresetSectionValidationError(
                        f"Could not read section composition layer {layer['path']}: {exc}"
                    ) from exc
                return None
            extension_id = layer.get("extension_id")
            extension_dir = layer.get("extension_dir")
            if extension_id and extension_dir:
                from ..agents import CommandRegistrar

                text = CommandRegistrar.rewrite_extension_paths(
                    text, extension_id, extension_dir
                )
            return text

        # If the top (highest-priority) layer is replace, it wins entirely —
        # lower layers are irrelevant regardless of their strategies.
        if layers[0]["strategy"] == "replace":
            return _read_layer_content(layers[0])

        # Composition: build content bottom-up from the effective base.
        # The base is the nearest replace layer scanning from highest priority
        # downward. Only layers above the base contribute to composition.
        #
        # layers is ordered highest-priority first. We process in reverse.
        reversed_layers = list(reversed(layers))

        # Find the effective base: scan from highest priority (layers[0]) downward
        # to find the nearest replace layer. Only compose layers above that base.
        # layers is highest-priority first; reversed_layers is lowest first.
        base_layer_idx = None  # index in layers[] (highest-priority first)
        for idx, layer in enumerate(layers):
            if layer["strategy"] == "replace":
                base_layer_idx = idx
                break

        if base_layer_idx is None:
            if section_composition:
                raise PresetSectionValidationError(
                    f"Template '{template_name}' has section replacements but no replace base"
                )
            return None  # no replace base found

        # Convert to reversed_layers index
        base_reversed_idx = len(layers) - 1 - base_layer_idx
        content = _read_layer_content(layers[base_layer_idx])
        if content is None:
            return None
        # Compose only the layers above the base (higher priority = lower index in layers,
        # higher index in reversed_layers). Process bottom-up from base+1.
        start_idx = base_reversed_idx + 1

        # For command composition, strip frontmatter from each layer to avoid
        # leaking YAML metadata into the composed body. The highest-priority
        # layer's frontmatter will be reattached at the end.
        is_command = template_type == "command" and any(
            layer["strategy"] != "replace-section"
            for layer in layers[:base_layer_idx]
        )
        top_frontmatter_text = None
        base_frontmatter_text = None

        def _split_frontmatter(text: str) -> tuple:
            """Return (frontmatter_block_with_fences, body) or (None, text).

            Uses line-based fence detection (fence is ``---`` on its own line,
            trailing whitespace allowed) to avoid false matches on ``---``
            inside YAML values.
            """
            frontmatter_text = text.removeprefix("\ufeff")
            lines = frontmatter_text.splitlines(keepends=True)
            if not lines or not _is_frontmatter_fence(lines[0]):
                return None, text

            fence_end = -1
            for i, line in enumerate(lines[1:], start=1):
                if _is_frontmatter_fence(line):
                    fence_end = i
                    break

            if fence_end == -1:
                return None, text

            fm_block = "".join(lines[:fence_end + 1]).rstrip("\r\n")
            body = "".join(lines[fence_end + 1:])
            return fm_block, body

        if is_command:
            fm, body = _split_frontmatter(content)
            if fm:
                top_frontmatter_text = fm
                base_frontmatter_text = fm
                content = body

        def _render_command(body: str) -> str:
            if not is_command or not top_frontmatter_text:
                return body

            def _parse_fm_yaml(fm_block: str) -> dict:
                try:
                    parsed = yaml.safe_load("\n".join(fm_block.splitlines()[1:-1])) or {}
                except yaml.YAMLError:
                    return {}
                return parsed if isinstance(parsed, dict) else {}

            top_fm = _parse_fm_yaml(top_frontmatter_text)
            if base_frontmatter_text and base_frontmatter_text != top_frontmatter_text:
                base_fm = _parse_fm_yaml(base_frontmatter_text)
                for key in ("scripts", "agent_scripts", "argument-hint"):
                    if key not in top_fm and key in base_fm:
                        top_fm[key] = base_fm[key]
            top_fm.pop("strategy", None)
            if not top_fm:
                return body
            return "---\n" + dump_frontmatter(top_fm) + "\n---\n\n" + body

        # Apply composition layers from bottom to top
        for layer in reversed_layers[start_idx:]:
            try:
                layer_content = (
                    layer["path"].read_bytes().decode("utf-8") if section_composition
                    else layer["path"].read_text(encoding="utf-8")
                )
            except (OSError, UnicodeDecodeError) as exc:
                if section_composition:
                    raise PresetSectionValidationError(
                        f"Could not read section composition layer {layer['path']}: {exc}"
                    ) from exc
                # Same tolerance as _read_layer_content: an unreadable layer
                # means the composed result cannot be produced.
                return None
            strategy = layer["strategy"]

            if strategy == "replace-section":
                command_prefix = _render_command("")
                try:
                    content = replace_section(
                        command_prefix + content, layer_content, layer["selector"],
                        preset=layer["preset_id"], contribution=str(layer["path"]),
                        artifact=template_name,
                    )
                except SectionReplacementError as exc:
                    raise PresetSectionValidationError(str(exc)) from exc
                content = content[len(command_prefix):]
                continue

            if is_command:
                fm, layer_body = _split_frontmatter(layer_content)
                layer_content = layer_body
                # Track the highest-priority frontmatter seen;
                # replace layers reset both top and base frontmatter since
                # they replace the entire command including metadata.
                if strategy == "replace":
                    top_frontmatter_text = fm
                    base_frontmatter_text = fm
                elif fm:
                    top_frontmatter_text = fm

            if strategy == "replace":
                content = layer_content
            elif strategy == "prepend":
                content = layer_content + "\n\n" + content
            elif strategy == "append":
                content = content + "\n\n" + layer_content
            elif strategy == "wrap":
                if template_type == "script":
                    placeholder = "$CORE_SCRIPT"
                else:
                    placeholder = "{CORE_TEMPLATE}"
                if placeholder not in layer_content:
                    raise PresetValidationError(
                        f"Wrap strategy in '{layer['source']}' is missing "
                        f"the {placeholder} placeholder. The wrapper must "
                        f"contain {placeholder} to indicate where the "
                        f"lower-priority content should be inserted."
                    )
                content = layer_content.replace(placeholder, content)

        return _render_command(content)


===== ARQUIVO: src/specify_cli/presets/catalog/__init__.py =====
"""Registration for the nested ``specify preset catalog`` command group.

Command handlers live in ``command_*.py`` modules.
"""

from __future__ import annotations

import typer

catalog_app = typer.Typer(
    name="catalog",
    help="Manage preset catalogs",
    add_completion=False,
)


def register(app: typer.Typer) -> None:
    """Attach the catalog command group to the preset Typer app."""
    # isort: off
    from . import command_list  # noqa: F401 — registers handler via decorator
    from . import command_add  # noqa: F401 — registers handler via decorator
    from . import command_remove  # noqa: F401 — registers handler via decorator
    # isort: on

    app.add_typer(catalog_app, name="catalog")


===== ARQUIVO: src/specify_cli/presets/catalog/command_add.py =====
"""Implementation of the ``specify preset catalog add`` command."""

from __future__ import annotations

import typer
import yaml
from rich.markup import escape as _escape_markup

from ..._console import console
from . import catalog_app


@catalog_app.command("add")
def preset_catalog_add(
    url: str = typer.Argument(help="Catalog URL (must use HTTPS)"),
    name: str = typer.Option(..., "--name", help="Catalog name"),
    priority: int = typer.Option(
        10, "--priority", help="Priority (lower = higher priority)"
    ),
    install_allowed: bool = typer.Option(
        False,
        "--install-allowed/--no-install-allowed",
        help="Allow presets from this catalog to be installed",
    ),
    description: str = typer.Option(
        "", "--description", help="Description of the catalog"
    ),
):
    """Add a catalog to .specify/preset-catalogs.yml."""
    from ... import _display_project_path, _require_specify_project
    from .. import PresetCatalog, PresetValidationError

    project_root = _require_specify_project()
    specify_dir = project_root / ".specify"

    # Validate URL
    tmp_catalog = PresetCatalog(project_root)
    try:
        tmp_catalog._validate_catalog_url(url)
    except PresetValidationError as e:
        console.print(f"[red]Error:[/red] {_escape_markup(str(e))}")
        raise typer.Exit(1)

    config_path = specify_dir / "preset-catalogs.yml"

    # Load existing config
    if config_path.exists():
        try:
            config = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        except Exception as e:  # noqa: BLE001 - preserve CLI error boundary
            config_label = _display_project_path(project_root, config_path)
            console.print(
                f"[red]Error:[/red] Failed to read {_escape_markup(str(config_label))}: {_escape_markup(str(e))}"
            )
            raise typer.Exit(1)
        if config is None:
            config = {}
        elif not isinstance(config, dict):
            console.print(
                "[red]Error:[/red] Invalid catalog config: expected a mapping."
            )
            raise typer.Exit(1)
    else:
        config = {}

    catalogs = config.get("catalogs", [])
    if not isinstance(catalogs, list):
        console.print(
            "[red]Error:[/red] Invalid catalog config: 'catalogs' must be a list."
        )
        raise typer.Exit(1)

    # Only rendering is escaped — the raw values are what get persisted and
    # compared below, so a name containing markup still round-trips exactly.
    safe_name = _escape_markup(str(name))
    safe_url = _escape_markup(str(url))

    entry = {
        "name": name,
        "url": url,
        "priority": priority,
        "install_allowed": install_allowed,
        "description": description,
    }

    # Check for duplicate name
    for existing in catalogs:
        if isinstance(existing, dict) and existing.get("name") == name:
            if all(
                existing.get(field) == entry[field]
                for field in (
                    "url",
                    "priority",
                    "install_allowed",
                    "description",
                )
            ):
                return
            console.print(
                f"[yellow]Warning:[/yellow] A catalog named '{safe_name}' already exists."
            )
            console.print(
                "Use 'specify preset catalog remove' first, or choose a different name."
            )
            raise typer.Exit(1)

    catalogs.append(entry)

    config["catalogs"] = catalogs
    config_path.write_text(
        yaml.safe_dump(
            config, default_flow_style=False, sort_keys=False, allow_unicode=True
        ),
        encoding="utf-8",
    )

    install_label = "install allowed" if install_allowed else "discovery only"
    console.print(
        f"\n[green]✓[/green] Added catalog '[bold]{safe_name}[/bold]' ({install_label})"
    )
    console.print(f"  URL: {safe_url}")
    console.print(f"  Priority: {priority}")
    config_label = _escape_markup(str(_display_project_path(project_root, config_path)))
    console.print(f"\nConfig saved to {config_label}")


===== ARQUIVO: src/specify_cli/presets/catalog/command_list.py =====
"""Implementation of the ``specify preset catalog list`` command."""

from __future__ import annotations

import os
from pathlib import Path

import typer
from rich.markup import escape as _escape_markup

from ..._console import console
from . import catalog_app


@catalog_app.command("list")
def preset_catalog_list():
    """List all active preset catalogs."""
    from ... import _display_project_path, _require_specify_project
    from .. import PresetCatalog, PresetValidationError

    project_root = _require_specify_project()
    catalog = PresetCatalog(project_root)

    try:
        active_catalogs = catalog.get_active_catalogs()
    except PresetValidationError as e:
        console.print(f"[red]Error:[/red] {_escape_markup(str(e))}")
        raise typer.Exit(1)

    console.print("\n[bold cyan]Active Preset Catalogs:[/bold cyan]\n")
    for entry in active_catalogs:
        install_str = (
            "[green]install allowed[/green]"
            if entry.install_allowed
            else "[yellow]discovery only[/yellow]"
        )
        console.print(
            f"  [bold]{_escape_markup(str(entry.name))}[/bold] (priority {entry.priority})"
        )
        if entry.description:
            console.print(f"     {_escape_markup(str(entry.description))}")
        console.print(f"     URL: {_escape_markup(str(entry.url))}")
        console.print(f"     Install: {install_str}")
        console.print()

    config_path = project_root / ".specify" / "preset-catalogs.yml"
    user_config_path = Path.home() / ".specify" / "preset-catalogs.yml"
    if os.environ.get("SPECKIT_PRESET_CATALOG_URL"):
        console.print(
            "[dim]Catalog configured via SPECKIT_PRESET_CATALOG_URL environment variable.[/dim]"
        )
    else:
        try:
            proj_loaded = (
                config_path.exists()
                and catalog._load_catalog_config(config_path) is not None
            )
        except PresetValidationError:
            proj_loaded = False
        if proj_loaded:
            console.print(
                f"[dim]Config: {_display_project_path(project_root, config_path)}[/dim]"
            )
        else:
            try:
                user_loaded = (
                    user_config_path.exists()
                    and catalog._load_catalog_config(user_config_path) is not None
                )
            except PresetValidationError:
                user_loaded = False
            if user_loaded:
                console.print("[dim]Config: ~/.specify/preset-catalogs.yml[/dim]")
            else:
                console.print("[dim]Using built-in default catalog stack.[/dim]")
                console.print(
                    "[dim]Add .specify/preset-catalogs.yml to customize.[/dim]"
                )


===== ARQUIVO: src/specify_cli/presets/catalog/command_remove.py =====
"""Implementation of the ``specify preset catalog remove`` command."""

from __future__ import annotations

import typer
import yaml
from rich.markup import escape as _escape_markup

from ..._console import console
from . import catalog_app


@catalog_app.command("remove")
def preset_catalog_remove(
    name: str = typer.Argument(help="Catalog name to remove"),
):
    """Remove a catalog from .specify/preset-catalogs.yml."""
    from ... import _require_specify_project

    project_root = _require_specify_project()
    specify_dir = project_root / ".specify"

    config_path = specify_dir / "preset-catalogs.yml"
    if not config_path.exists():
        console.print(
            "[red]Error:[/red] No preset catalog config found. Nothing to remove."
        )
        raise typer.Exit(1)

    try:
        config = yaml.safe_load(config_path.read_text(encoding="utf-8"))
    except Exception as e:  # noqa: BLE001 - preserve CLI error boundary
        console.print(f"[red]Error:[/red] Failed to read preset catalog config: {e}")
        raise typer.Exit(1)
    if config is None:
        config = {}
    elif not isinstance(config, dict):
        console.print("[red]Error:[/red] Invalid catalog config: expected a mapping.")
        raise typer.Exit(1)

    catalogs = config.get("catalogs", [])
    if not isinstance(catalogs, list):
        console.print(
            "[red]Error:[/red] Invalid catalog config: 'catalogs' must be a list."
        )
        raise typer.Exit(1)
    for index, entry in enumerate(catalogs):
        if not isinstance(entry, dict):
            console.print(
                f"[red]Error:[/red] Invalid catalog entry at index {index}: "
                f"expected a mapping, got {type(entry).__name__}"
            )
            raise typer.Exit(1)
    # Rendering only — the raw name drives the comparison below.
    safe_name = _escape_markup(str(name))

    original_count = len(catalogs)
    catalogs = [c for c in catalogs if c.get("name") != name]

    if len(catalogs) == original_count:
        console.print(f"[red]Error:[/red] Catalog '{safe_name}' not found.")
        raise typer.Exit(1)

    config["catalogs"] = catalogs
    config_path.write_text(
        yaml.safe_dump(
            config, default_flow_style=False, sort_keys=False, allow_unicode=True
        ),
        encoding="utf-8",
    )

    console.print(f"[green]✓[/green] Removed catalog '{safe_name}'")
    if not catalogs:
        console.print(
            "\n[dim]No project catalogs remain. The CLI will check the environment "
            "override, user configuration, then built-in defaults.[/dim]"
        )


===== ARQUIVO: src/specify_cli/presets/command_add.py =====
"""Implementation of the ``specify preset add`` command."""

from __future__ import annotations

import os
from pathlib import Path

import typer
from packaging.version import InvalidVersion, Version
from rich.markup import escape as _escape_markup

from .._console import console
from .._download_security import (
    archive_format_from_name,
    archive_suffix,
    detect_archive_format,
    is_https_or_localhost_http,
    is_safe_download_redirect,
)
from . import _commands
from ._catalog_versions import select_release
from ._commands import preset_app


def _warn_unmet_extension_dependencies(manager, manifest) -> None:
    """Warn when a preset's declared extension dependencies are unsatisfied.

    A preset whose command overrides call into an extension is inert without
    it, but the overrides still fall through to the core workflow, so nothing
    breaks -- it just silently does less than the user expects. Naming the
    missing extension and the command that installs it turns that silence into
    something actionable. See issue #4231.
    """
    from ..extensions._commands import _command_safe_id

    unmet = manager.find_unmet_extension_dependencies(manifest)
    if not unmet:
        return

    console.print()
    console.print(
        "[yellow]![/yellow]  This preset depends on extensions that are not satisfied:"
    )
    needs_catalog = False
    for dep in unmet:
        uses_catalog = False
        extension_id = _escape_markup(dep["id"])
        # The displayed id only needs Rich escaping, but a suggested command
        # has to survive Typer's parser: `^[a-z0-9-]+$` admits a leading
        # hyphen, so an id like `--force` would render as an option rather
        # than the positional argument. _command_safe_id substitutes a
        # placeholder in that case, the same way extension commands do.
        command_id = _command_safe_id(dep["id"])
        reason = dep["reason"]
        # The remediation has to match the reason. `extension add` refuses an
        # already-installed extension without --force, and `extension update`
        # only moves forward to the catalog release. A general PEP 440
        # constraint may require an exact version, an upper bound, or a
        # downgrade, so do not promise that update will satisfy it.
        if reason == "missing":
            console.print(f"    [yellow]{extension_id}[/yellow] is not installed")
            label, remedy = "Install with", f"specify extension add {command_id}"
            uses_catalog = True
        elif reason == "corrupt":
            console.print(
                f"    [yellow]{extension_id}[/yellow] has an unreadable registry entry"
            )
            # is_installed() still counts the key, so a plain add is refused.
            label = "Reinstall with"
            remedy = f"specify extension add {command_id} --force"
            uses_catalog = True
        elif reason == "stale":
            console.print(
                f"    [yellow]{extension_id}[/yellow] is registered but its "
                "files are missing"
            )
            label = "Reinstall with"
            remedy = f"specify extension add {command_id} --force"
            uses_catalog = True
        elif reason == "disabled":
            console.print(
                f"    [yellow]{extension_id}[/yellow] is installed but disabled"
            )
            label, remedy = "Enable with", f"specify extension enable {command_id}"
        else:
            console.print(
                f"    [yellow]{extension_id}[/yellow] "
                f"{_escape_markup(dep['installed'])} does not satisfy "
                f"{_escape_markup(dep['version'])}"
            )
            label = "Needs"
            remedy = (
                f"a release of {command_id} satisfying {_escape_markup(dep['version'])}"
            )
        console.print(f"      {label}: {remedy}")
        needs_catalog = needs_catalog or uses_catalog
    console.print()
    # The consequence differs by reason and must not be overstated. An
    # unavailable extension contributes nothing, so those features are simply
    # inert. A version mismatch is the opposite: the extension is installed and
    # enabled, so the preset does invoke it -- the combination is just untested
    # against the declared constraint, which is not the same as "safe".
    console.print("[dim]The preset is installed.[/dim]")
    if any(
        dep["reason"] in ("missing", "corrupt", "stale", "disabled") for dep in unmet
    ):
        console.print(
            "[dim]Anything relying on an unavailable extension does nothing "
            "until that is resolved.[/dim]"
        )
    if any(dep["reason"] == "version" for dep in unmet):
        console.print(
            "[dim]Where only a version constraint is unmet the extension is "
            "still used, so it may not behave as the preset expects.[/dim]"
        )
    if needs_catalog:
        # `extension add <id>` resolves through the catalogs, and the default
        # community catalog is discovery-only, so installing by id is refused
        # for anything listed only there -- true of every extension motivating
        # this feature. Knowing which applies would mean a catalog fetch, and
        # this runs on an install path that touches no network, so describe
        # the outcome instead of asserting the command succeeds. The rejection
        # itself prints the exact --from form, so this is a signpost rather
        # than a dead end.
        console.print(
            "[dim]If an extension is listed only in a discovery-only catalog, "
            "that command is refused and prints the "
            "--from <archive-url> form to use instead.[/dim]"
        )


# ===== Preset Commands =====


@preset_app.command("add")
def preset_add(
    preset_id: str = typer.Argument(None, help="Preset ID to install from catalog"),
    from_url: str = typer.Option(
        None,
        "--from",
        help="Install from a .zip, .tar.gz, or .tgz URL",
    ),
    dev: str = typer.Option(
        None, "--dev", help="Install from local directory (development mode)"
    ),
    priority: int = typer.Option(
        10,
        "--priority",
        help="Resolution priority (lower = higher precedence, default 10)",
    ),
    version: str | None = typer.Option(
        None, "--version", help="Install an exact version from a catalog"
    ),
):
    """Install a preset."""
    from .. import _locate_bundled_preset, _require_specify_project, get_speckit_version
    from . import (
        PresetCatalog,
        PresetCompatibilityError,
        PresetError,
        PresetManager,
        PresetValidationError,
    )

    project_root = _require_specify_project()
    _commands._validate_priority(priority)
    # Direct callers of the command function receive Typer's OptionInfo default.
    if not isinstance(version, str):
        version = None
    if version is not None and (
        not version.strip()
        or dev is not None
        or from_url is not None
        or not preset_id
    ):
        console.print(
            "[red]Error:[/red] --version requires a catalog preset ID "
            "(without --dev or --from)."
        )
        raise typer.Exit(1)

    manager = PresetManager(project_root)
    speckit_version = get_speckit_version()

    try:
        if dev:
            dev_path = Path(dev).resolve()
            if not dev_path.exists():
                console.print(f"[red]Error:[/red] Directory not found: {dev}")
                raise typer.Exit(1)

            console.print(f"Installing preset from [cyan]{dev_path}[/cyan]...")
            manifest = manager.install_from_directory(
                dev_path, speckit_version, priority
            )
            console.print(
                f"[green]✓[/green] Preset '{_escape_markup(str(manifest.name))}' v{_escape_markup(str(manifest.version))} installed (priority {priority})"
            )

        elif from_url:
            # Validate URL scheme before downloading
            from urllib.parse import urlparse as _urlparse

            try:
                _parsed = _urlparse(from_url)
                _ = _parsed.port
            except ValueError:
                console.print(
                    f"[red]Error:[/red] Invalid URL: {_escape_markup(from_url)}"
                )
                raise typer.Exit(1)

            def _validate_download_redirect(old_url, new_url):
                if not is_safe_download_redirect(old_url, new_url):
                    import urllib.error

                    raise urllib.error.URLError(
                        "redirect target must use HTTPS without entering a local "
                        "target, or stay within loopback over HTTP"
                    )

            if not is_https_or_localhost_http(from_url):
                console.print(
                    "[red]Error:[/red] URL must use HTTPS with a hostname and be "
                    "a valid URL with a host. HTTP is only allowed for localhost, "
                    "127.0.0.1, and ::1."
                )
                raise typer.Exit(1)

            console.print(
                f"Installing preset from [cyan]{_escape_markup(from_url)}[/cyan]..."
            )
            import tempfile
            import urllib.error

            with tempfile.TemporaryDirectory() as tmpdir:
                archive_path = Path(tmpdir) / "preset.archive"
                try:
                    from specify_cli.authentication.github_http import (
                        resolve_github_release_asset_api_url,
                    )
                    from specify_cli.authentication.http import github_provider_hosts
                    from specify_cli.authentication.http import open_url as _open_url

                    _preset_extra_headers = None
                    _resolved_from_url = resolve_github_release_asset_api_url(
                        from_url, _open_url, github_hosts=github_provider_hosts()
                    )
                    if _resolved_from_url:
                        from_url = _resolved_from_url
                        _preset_extra_headers = {"Accept": "application/octet-stream"}

                    with _open_url(
                        from_url,
                        timeout=60,
                        extra_headers=_preset_extra_headers,
                        redirect_validator=_validate_download_redirect,
                    ) as response:
                        final_url = (
                            response.geturl()
                            if hasattr(response, "geturl")
                            else from_url
                        )
                        if not is_https_or_localhost_http(final_url):
                            console.print(
                                "[red]Error:[/red] Preset URL redirected to a disallowed URL: "
                                f"{final_url}. Redirect targets must use HTTPS with a hostname, "
                                "or HTTP for localhost (127.0.0.1, ::1)."
                            )
                            raise typer.Exit(1)
                        archive_data = _commands.read_response_limited(
                            response,
                            error_type=PresetError,
                            label=f"preset {from_url}",
                        )
                        content_type = (
                            response.getheader("Content-Type")
                            if hasattr(response, "getheader")
                            else None
                        )
                    archive_path.write_bytes(archive_data)
                    format_source = (
                        final_url
                        if archive_format_from_name(final_url) is not None
                        else from_url
                    )
                    archive_format = detect_archive_format(
                        archive_path,
                        source_name=format_source,
                        content_type=content_type,
                        error_type=PresetError,
                    )
                    detected_path = archive_path.with_suffix(
                        archive_suffix(archive_format)
                    )
                    os.replace(archive_path, detected_path)
                    archive_path = detected_path
                except (urllib.error.URLError, PresetError) as e:
                    console.print(
                        f"[red]Error:[/red] Failed to download: "
                        f"{_escape_markup(str(e))}"
                    )
                    raise typer.Exit(1)

                manifest = manager.install_from_zip(
                    archive_path,
                    speckit_version,
                    priority,
                )

            console.print(
                f"[green]✓[/green] Preset '{_escape_markup(str(manifest.name))}' v{_escape_markup(str(manifest.version))} installed (priority {priority})"
            )

        elif preset_id:
            # Try bundled preset first, then catalog
            bundled_path = _locate_bundled_preset(preset_id) if version is None else None
            if bundled_path:
                console.print(f"Installing bundled preset [cyan]{preset_id}[/cyan]...")
                manifest = manager.install_from_directory(
                    bundled_path, speckit_version, priority
                )
                console.print(
                    f"[green]✓[/green] Preset '{_escape_markup(str(manifest.name))}' v{_escape_markup(str(manifest.version))} installed (priority {priority})"
                )
            else:
                catalog = PresetCatalog(project_root)
                pack_info = catalog.get_pack_info(preset_id)

                if not pack_info:
                    console.print(
                        f"[red]Error:[/red] Preset '{preset_id}' not found in catalog"
                    )
                    raise typer.Exit(1)

                if version is not None:
                    if not pack_info.get("_install_allowed", True):
                        console.print(
                            f"[red]Error:[/red] Preset '{_escape_markup(preset_id)}' "
                            "is from a discovery-only catalog (install not allowed)."
                        )
                        raise typer.Exit(1)
                    selected = select_release(pack_info, version)
                    if selected is None:
                        console.print(
                            f"[red]Error:[/red] Preset '{_escape_markup(preset_id)}' "
                            f"has no catalog release for version {_escape_markup(version)}."
                        )
                        raise typer.Exit(1)
                    pack_info = selected

                # Bundled presets should have been caught above; if we reach
                # here the bundled files are missing from the installation.
                if pack_info.get("bundled") and not pack_info.get("download_url"):
                    packaged = _locate_bundled_preset(preset_id)
                    if version is not None and packaged is not None:
                        from . import PresetManifest

                        packaged_manifest = PresetManifest(packaged / "preset.yml")
                        try:
                            matches = Version(packaged_manifest.version) == Version(
                                pack_info["version"]
                            )
                        except InvalidVersion:
                            matches = False
                        if packaged_manifest.id == preset_id and matches:
                            manifest = manager.install_from_directory(
                                packaged, speckit_version, priority
                            )
                            console.print(
                                f"[green]✓[/green] Preset '{_escape_markup(str(manifest.name))}' v{_escape_markup(str(manifest.version))} installed (priority {priority})"
                            )
                            _commands._warn_unmet_extension_dependencies(manager, manifest)
                            return
                    from ..extensions import REINSTALL_COMMAND

                    console.print(
                        f"[red]Error:[/red] Preset '{_escape_markup(preset_id)}' is bundled with spec-kit "
                        "but the requested version could not be found in the installed package."
                    )
                    console.print(
                        "\nThis usually means the spec-kit installation is incomplete or corrupted."
                    )
                    console.print("Try reinstalling spec-kit:")
                    console.print(f"  {REINSTALL_COMMAND}")
                    raise typer.Exit(1)

                if not pack_info.get("_install_allowed", True):
                    catalog_name = pack_info.get("_catalog_name", "unknown")
                    console.print(
                        f"[red]Error:[/red] Preset '{preset_id}' is from the '{catalog_name}' catalog which is discovery-only (install not allowed)."
                    )
                    console.print(
                        "Add the catalog with --install-allowed or install from the preset's repository directly with --from."
                    )
                    raise typer.Exit(1)

                console.print(
                    f"Installing preset [cyan]{_escape_markup(str(pack_info.get('name', preset_id)))}[/cyan]..."
                )

                try:
                    archive_path = (
                        catalog.download_pack_info(pack_info)
                        if version is not None
                        else catalog.download_pack(preset_id)
                    )
                    manifest = manager.install_from_zip(
                        archive_path,
                        speckit_version,
                        priority,
                        catalog_name=pack_info.get("_catalog_name"),
                        **(
                            {"expected_id": preset_id, "expected_version": pack_info["version"]}
                            if version is not None
                            else {}
                        ),
                    )
                    console.print(
                        f"[green]✓[/green] Preset '{_escape_markup(str(manifest.name))}' v{_escape_markup(str(manifest.version))} installed (priority {priority})"
                    )
                finally:
                    if "archive_path" in locals() and archive_path.exists():
                        archive_path.unlink(missing_ok=True)
        else:
            console.print(
                "[red]Error:[/red] Specify a preset ID, --from URL, or --dev path"
            )
            raise typer.Exit(1)

        # Every install path above binds `manifest` and the no-source branch
        # exits, so one call here covers --dev, --from, and catalog installs
        # alike. Warns rather than fails: the preset is installed and its
        # overrides fall through to the core workflow without the extension.
        _commands._warn_unmet_extension_dependencies(manager, manifest)

    except PresetCompatibilityError as e:
        console.print(f"[red]Compatibility Error:[/red] {_escape_markup(str(e))}")
        raise typer.Exit(1)
    except PresetValidationError as e:
        console.print(f"[red]Validation Error:[/red] {_escape_markup(str(e))}")
        raise typer.Exit(1)
    except PresetError as e:
        console.print(f"[red]Error:[/red] {_escape_markup(str(e))}")
        raise typer.Exit(1)


===== ARQUIVO: src/specify_cli/presets/command_disable.py =====
"""Implementation of the ``specify preset disable`` command."""

from __future__ import annotations

import typer

from .._console import console
from ._commands import preset_app


@preset_app.command("disable")
def preset_disable(
    preset_id: str = typer.Argument(help="Preset ID to disable"),
):
    """Disable a preset without removing it."""
    from .. import _require_specify_project
    from . import PresetManager

    project_root = _require_specify_project()
    manager = PresetManager(project_root)

    # Check if preset is installed
    if not manager.registry.is_installed(preset_id):
        console.print(f"[red]Error:[/red] Preset '{preset_id}' is not installed")
        raise typer.Exit(1)

    # Get current metadata
    metadata = manager.registry.get(preset_id)
    if metadata is None or not isinstance(metadata, dict):
        console.print(
            f"[red]Error:[/red] Preset '{preset_id}' not found in registry (corrupted state)"
        )
        raise typer.Exit(1)

    if not metadata.get("enabled", True):
        console.print(f"[yellow]Preset '{preset_id}' is already disabled[/yellow]")
        raise typer.Exit(0)

    # Disable the preset
    manager.registry.update(preset_id, {"enabled": False})
    manager.reconcile_constitution(
        f"Failed to reconcile constitution after disabling preset {preset_id}"
    )

    console.print(f"[green]✓[/green] Preset '{preset_id}' disabled")
    console.print("\nTemplates from this preset will be skipped during resolution.")
    console.print(
        "[dim]Note: Previously registered commands/skills remain active until preset removal.[/dim]"
    )
    console.print(f"To re-enable: specify preset enable {preset_id}")


===== ARQUIVO: src/specify_cli/presets/command_enable.py =====
"""Implementation of the ``specify preset enable`` command."""

from __future__ import annotations

import typer

from .._console import console
from ._commands import preset_app


@preset_app.command("enable")
def preset_enable(
    preset_id: str = typer.Argument(help="Preset ID to enable"),
):
    """Enable a disabled preset."""
    from .. import _require_specify_project
    from . import PresetManager

    project_root = _require_specify_project()
    manager = PresetManager(project_root)

    # Check if preset is installed
    if not manager.registry.is_installed(preset_id):
        console.print(f"[red]Error:[/red] Preset '{preset_id}' is not installed")
        raise typer.Exit(1)

    # Get current metadata
    metadata = manager.registry.get(preset_id)
    if metadata is None or not isinstance(metadata, dict):
        console.print(
            f"[red]Error:[/red] Preset '{preset_id}' not found in registry (corrupted state)"
        )
        raise typer.Exit(1)

    if metadata.get("enabled", True):
        console.print(f"[yellow]Preset '{preset_id}' is already enabled[/yellow]")
        raise typer.Exit(0)

    # Enable the preset
    manager.registry.update(preset_id, {"enabled": True})
    manager.reconcile_constitution(
        f"Failed to reconcile constitution after enabling preset {preset_id}"
    )

    console.print(f"[green]✓[/green] Preset '{preset_id}' enabled")
    console.print("\nTemplates from this preset will now be included in resolution.")
    console.print(
        "[dim]Note: Previously registered commands/skills remain active.[/dim]"
    )


===== ARQUIVO: src/specify_cli/presets/command_info.py =====
"""Implementation of the ``specify preset info`` command."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from ._catalog import PresetCatalogValidationError
from ._catalog_versions import available_versions
from .._installed_info_json import preset_info_item
from .._installed_list_json import InstalledListJSONCommand, emit_json, emit_json_error
from .._project import resolve_specify_project_root
from ._commands import preset_app


@preset_app.command("info", cls=InstalledListJSONCommand)
def preset_info(
    preset_id: str = typer.Argument(..., help="Preset ID to get info about"),
    versions: bool = typer.Option(False, "--versions", help="List catalog versions"),
    json_output: bool = typer.Option(
        False, "--json", help="Output the installed preset as JSON"
    ),
):
    """Show detailed information about a preset."""
    from .. import _require_specify_project
    from ..extensions import normalize_priority
    from . import PresetCatalog, PresetError, PresetManager

    # Direct compatibility callers receive Typer's OptionInfo default rather
    # than a parsed bool; only the CLI's explicit True enables JSON output.
    if json_output is True:
        if versions is True:
            emit_json_error(ValueError("--json cannot be combined with --versions"), exit_code=2)
        try:
            manager = PresetManager(resolve_specify_project_root())
            emit_json(preset_info_item(manager.list_installed(), manager, preset_id))
            return
        except Exception as error:  # noqa: BLE001 - emit the JSON error contract
            emit_json_error(error)

    project_root = _require_specify_project()
    safe_preset_id = _escape_markup(str(preset_id))
    if versions is True:
        catalog = PresetCatalog(project_root)
        try:
            pack_info = catalog.get_pack_info(preset_id)
            available = available_versions(pack_info) if pack_info else []
        except PresetError as exc:
            console.print(f"[red]Error:[/red] {_escape_markup(str(exc))}")
            raise typer.Exit(1) from exc
        if not available:
            console.print(
                f"[red]Error:[/red] No catalog versions found for {safe_preset_id}."
            )
            raise typer.Exit(1)
        console.print(f"Catalog versions for {safe_preset_id}:")
        for index, item in enumerate(available):
            console.print(
                f"  {_escape_markup(item)}{' (current)' if index == 0 else ''}"
            )
        if not pack_info.get("_install_allowed", True):
            console.print("[yellow]Discovery only; catalog installation is disabled.[/yellow]")
        return
    # Check if installed locally first
    manager = PresetManager(project_root)
    local_pack = manager.get_pack(preset_id)

    if local_pack:
        console.print(
            f"\n[bold cyan]Preset: {_escape_markup(str(local_pack.name))}[/bold cyan]\n"
        )
        console.print(f"  ID:          {_escape_markup(str(local_pack.id))}")
        console.print(f"  Version:     {_escape_markup(str(local_pack.version))}")
        console.print(f"  Description: {_escape_markup(str(local_pack.description))}")
        if local_pack.author:
            console.print(f"  Author:      {_escape_markup(str(local_pack.author))}")
        local_tags = local_pack.tags
        if isinstance(local_tags, list) and local_tags:
            tags_str = _escape_markup(", ".join(str(t) for t in local_tags))
            console.print(f"  Tags:        {tags_str}")
        console.print(f"  Templates:   {len(local_pack.templates)}")
        for tmpl in local_pack.templates:
            tmpl_name = _escape_markup(str(tmpl["name"]))
            tmpl_type = _escape_markup(str(tmpl["type"]))
            tmpl_desc = _escape_markup(str(tmpl.get("description", "")))
            console.print(f"    - {tmpl_name} ({tmpl_type}): {tmpl_desc}")
        repo = local_pack.data.get("preset", {}).get("repository")
        if repo:
            console.print(f"  Repository:  {_escape_markup(str(repo))}")
        license_val = local_pack.data.get("preset", {}).get("license")
        if license_val:
            console.print(f"  License:     {_escape_markup(str(license_val))}")
        console.print("\n  [green]Status: installed[/green]")
        # Get priority from registry
        pack_metadata = manager.registry.get(preset_id)
        priority = normalize_priority(
            pack_metadata.get("priority") if isinstance(pack_metadata, dict) else None
        )
        console.print(f"  [dim]Priority:[/dim] {priority}")
        console.print()
        return

    # Fall back to catalog
    catalog = PresetCatalog(project_root)
    try:
        pack_info = catalog.get_pack_info(preset_id)
    except PresetCatalogValidationError as exc:
        console.print(f"[red]Error:[/red] {_escape_markup(str(exc))}")
        raise typer.Exit(1) from exc
    except PresetError:
        pack_info = None

    if not pack_info:
        console.print(
            f"[red]Error:[/red] Preset '{safe_preset_id}' not found (not installed and not in catalog)"
        )
        raise typer.Exit(1)

    name = _escape_markup(str(pack_info.get("name", preset_id)))
    console.print(f"\n[bold cyan]Preset: {name}[/bold cyan]\n")
    console.print(f"  ID:          {_escape_markup(str(pack_info['id']))}")
    console.print(
        f"  Version:     {_escape_markup(str(pack_info.get('version', '?')))}"
    )
    console.print(
        f"  Description: {_escape_markup(str(pack_info.get('description', '')))}"
    )
    if pack_info.get("author"):
        console.print(f"  Author:      {_escape_markup(str(pack_info['author']))}")
    catalog_tags = pack_info.get("tags", [])
    if isinstance(catalog_tags, list) and catalog_tags:
        catalog_tags_str = _escape_markup(", ".join(str(t) for t in catalog_tags))
        console.print(f"  Tags:        {catalog_tags_str}")
    if pack_info.get("repository"):
        console.print(f"  Repository:  {_escape_markup(str(pack_info['repository']))}")
    if pack_info.get("license"):
        console.print(f"  License:     {_escape_markup(str(pack_info['license']))}")
    console.print("\n  [yellow]Status: not installed[/yellow]")
    console.print(f"  Install with: [cyan]specify preset add {safe_preset_id}[/cyan]")
    console.print()


===== ARQUIVO: src/specify_cli/presets/command_list.py =====
"""Implementation of the ``specify preset list`` command."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from .._installed_list_json import (
    InstalledListJSONCommand,
    emit_json,
    emit_json_error,
    installed_list_item,
)
from .._project import resolve_specify_project_root
from ._commands import preset_app


@preset_app.command("list", cls=InstalledListJSONCommand)
def preset_list(
    json_output: bool = typer.Option(
        False, "--json", help="Output installed presets as JSON"
    ),
):
    """List installed presets."""
    from .. import _require_specify_project
    from . import PresetManager

    if json_output:
        try:
            project_root = resolve_specify_project_root()
            manager = PresetManager(project_root)
            installed = manager.list_installed()
            installed = sorted(
                installed,
                key=lambda pack: (pack.get("priority", 10), str(pack.get("id", ""))),
            )
            emit_json(
                [installed_list_item(pack, include_hooks=False) for pack in installed]
            )
            return
        except Exception as error:  # noqa: BLE001 - emit the JSON error contract
            emit_json_error(error)

    project_root = _require_specify_project()
    manager = PresetManager(project_root)
    installed = manager.list_installed()

    if not installed:
        console.print("[yellow]No presets installed.[/yellow]")
        console.print("\nInstall a preset with:")
        console.print("  [cyan]specify preset add <pack-name>[/cyan]")
        return

    # Sort by actual resolution precedence: lower priority number wins, ties
    # broken by preset id (matching PresetRegistry.list_by_priority()). This
    # keeps the printed order aligned with how presets are composed/resolved.
    installed = sorted(
        installed,
        key=lambda pack: (pack.get("priority", 10), str(pack.get("id", ""))),
    )

    console.print(
        "\n[bold cyan]Installed Presets[/bold cyan] [dim](in resolution order — highest precedence first)[/dim]\n"
    )
    for pack in installed:
        status = (
            "[green]enabled[/green]"
            if pack.get("enabled", True)
            else "[red]disabled[/red]"
        )
        pri = pack.get("priority", 10)
        name = _escape_markup(str(pack["name"]))
        pack_id = _escape_markup(str(pack["id"]))
        version = _escape_markup(str(pack["version"]))
        console.print(
            f"  [bold]{name}[/bold] ({pack_id}) v{version} — {status} — priority {pri}"
        )
        console.print(f"    {_escape_markup(str(pack['description']))}")
        tags = pack.get("tags", [])
        if isinstance(tags, list) and tags:
            tags_str = _escape_markup(", ".join(str(t) for t in tags))
            console.print(f"    [dim]Tags: {tags_str}[/dim]")
        console.print(f"    [dim]Templates: {pack['template_count']}[/dim]")
        console.print()

    console.print(
        "[dim]Lower priority number = higher precedence. Ties are broken by preset id (alphabetical).[/dim]"
    )


===== ARQUIVO: src/specify_cli/presets/command_remove.py =====
"""Implementation of the ``specify preset remove`` command."""

from __future__ import annotations

import typer

from .._console import console
from ._commands import preset_app


@preset_app.command("remove")
def preset_remove(
    preset_id: str = typer.Argument(..., help="Preset ID to remove"),
):
    """Remove an installed preset."""
    from .. import _require_specify_project
    from . import PresetManager

    project_root = _require_specify_project()
    manager = PresetManager(project_root)

    if not manager.registry.is_installed(preset_id):
        console.print(f"[red]Error:[/red] Preset '{preset_id}' is not installed")
        raise typer.Exit(1)

    if manager.remove(preset_id):
        console.print(f"[green]✓[/green] Preset '{preset_id}' removed successfully")
    else:
        console.print(f"[red]Error:[/red] Failed to remove preset '{preset_id}'")
        raise typer.Exit(1)


===== ARQUIVO: src/specify_cli/presets/command_resolve.py =====
"""Implementation of the ``specify preset resolve`` command."""

from __future__ import annotations

import re

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from ._commands import preset_app
from ._manifest import PresetSectionValidationError


@preset_app.command("resolve")
def preset_resolve(
    template_name: str = typer.Argument(
        ..., help="Artifact name to resolve (command, template, or script)"
    ),
):
    """Show which command, template or script will be resolved for a given name."""
    from .. import _require_specify_project
    from . import PresetResolver

    is_command = "." in template_name
    valid_name = (
        re.fullmatch(r"[a-z0-9-]+(?:\.[a-z0-9-]+)+", template_name)
        if is_command
        else re.fullmatch(r"[a-z0-9-]+", template_name)
    )
    if valid_name is None:
        typer.echo(
            f"Error: invalid template name '{template_name}'; "
            "use lowercase letters, digits, and hyphens, with non-empty "
            "dot-separated segments for commands",
            err=True,
        )
        raise typer.Exit(1)

    project_root = _require_specify_project()
    resolver = PresetResolver(project_root)
    template_type = "command" if is_command else "template"

    try:
        layers = resolver.collect_all_layers(template_name, template_type)
        if not layers and not is_command:
            # A preset may register an executable artifact as a script (e.g. a
            # .mjs adapter). Commands and templates win first, so a shared name
            # keeps its current meaning; scripts are the fallback.
            layers = resolver.collect_all_layers(template_name, "script")
            if layers:
                template_type = "script"
    except PresetSectionValidationError as exc:
        typer.echo(f"Error: {exc}", err=True)
        raise typer.Exit(1) from exc
    safe_template_name = _escape_markup(str(template_name))

    if layers:
        # Use the highest-priority layer for display because the final output
        # may be composed and may not map to resolve_with_source()'s single path.
        display_layer = layers[0]
        console.print(
            f"  [bold]{safe_template_name}[/bold]: "
            f"{_escape_markup(str(display_layer['path']))}"
        )
        console.print(
            f"    [dim](top layer from: "
            f"{_escape_markup(str(display_layer['source']))})[/dim]"
        )

        if display_layer["source"] == "project override":
            hidden_presets = [
                f"{layer['preset_id']} ({layer['strategy']})"
                for layer in layers[1:]
                if "preset_id" in layer
            ]
            if hidden_presets:
                typer.echo(f"Project override hides preset layers: {', '.join(hidden_presets)}.", err=True)

        has_composition = layers[0]["strategy"] != "replace" and any(
            layer["strategy"] != "replace" for layer in layers
        )
        if has_composition:
            # Verify composition is actually possible
            try:
                composed = resolver.resolve_content(template_name, template_type)
            except PresetSectionValidationError as exc:
                typer.echo(f"Error: {exc}", err=True)
                raise typer.Exit(1) from exc
            except Exception as exc:  # noqa: BLE001 - render composition failures
                composed = None
                console.print(
                    f"    [yellow]Warning: composition error: "
                    f"{_escape_markup(str(exc))}[/yellow]"
                )
            if composed is None:
                console.print(
                    "    [yellow]Warning: composition cannot produce output (no base layer with 'replace' strategy)[/yellow]"
                )
            else:
                console.print(
                    "    [dim]Final output is composed from multiple preset layers; the path above is the highest-priority contributing layer.[/dim]"
                )
            console.print("\n  [bold]Composition chain:[/bold]")
            # Compute the effective base: first replace layer scanning from
            # highest priority (matching resolve_content top-down logic).
            # Only show layers from the base upward (lower layers are ignored).
            effective_base_idx = None
            for idx, lyr in enumerate(layers):
                if lyr["strategy"] == "replace":
                    effective_base_idx = idx
                    break
            # Show only contributing layers (base and above)
            if effective_base_idx is not None:
                contributing = layers[: effective_base_idx + 1]
            else:
                contributing = layers
            for i, layer in enumerate(reversed(contributing)):
                strategy_label = layer["strategy"]
                if strategy_label == "replace" and i == 0:
                    strategy_label = "base"
                # Escape the literal bracket (\[) so Rich renders `[<strategy>]`
                # instead of parsing it as a style tag and swallowing the label,
                # mirroring `workflow info`'s step-graph line.
                console.print(
                    f"    {i + 1}. \\[{_escape_markup(str(strategy_label))}] "
                    f"{_escape_markup(str(layer['source']))} → "
                    f"{_escape_markup(str(layer['path']))}"
                )
    else:
        # No layers found — fall back to resolve_with_source for non-composition cases
        result = resolver.resolve_with_source(template_name, template_type)
        if result:
            console.print(
                f"  [bold]{safe_template_name}[/bold]: "
                f"{_escape_markup(str(result['path']))}"
            )
            console.print(
                f"    [dim](from: {_escape_markup(str(result['source']))})[/dim]"
            )
        else:
            console.print(f"  [yellow]{safe_template_name}[/yellow]: not found")
            console.print(
                "    [dim]No command, template or script with this name exists in the resolution stack[/dim]"
            )


===== ARQUIVO: src/specify_cli/presets/command_search.py =====
"""Implementation of the ``specify preset search`` command."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from ._commands import preset_app


@preset_app.command("search")
def preset_search(
    query: str = typer.Argument(None, help="Search query"),
    tag: str = typer.Option(None, "--tag", help="Filter by tag"),
    author: str = typer.Option(None, "--author", help="Filter by author"),
):
    """Search for presets in the catalog."""
    from .. import _require_specify_project
    from . import PresetCatalog, PresetError

    project_root = _require_specify_project()
    catalog = PresetCatalog(project_root)

    try:
        results = catalog.search(query=query, tag=tag, author=author)
    except PresetError as e:
        console.print(f"[red]Error:[/red] {_escape_markup(str(e))}")
        raise typer.Exit(1)

    if not results:
        console.print("[yellow]No presets found matching your criteria.[/yellow]")
        return

    console.print(f"\n[bold cyan]Presets ({len(results)} found):[/bold cyan]\n")
    for pack in results:
        name = _escape_markup(str(pack.get("name", pack["id"])))
        pack_id = _escape_markup(str(pack["id"]))
        version = _escape_markup(str(pack.get("version", "?")))
        console.print(f"  [bold]{name}[/bold] ({pack_id}) v{version}")
        console.print(f"    {_escape_markup(str(pack.get('description', '')))}")
        tags = pack.get("tags", [])
        if isinstance(tags, list) and tags:
            tags_str = _escape_markup(", ".join(str(t) for t in tags))
            console.print(f"    [dim]Tags: {tags_str}[/dim]")
        console.print()


===== ARQUIVO: src/specify_cli/presets/command_set_priority.py =====
"""Implementation of the ``specify preset set-priority`` command."""

from __future__ import annotations

import typer

from .._console import console
from . import _commands
from ._commands import preset_app


@preset_app.command("set-priority")
def preset_set_priority(
    preset_id: str = typer.Argument(help="Preset ID"),
    priority: int = typer.Argument(help="New priority (lower = higher precedence)"),
):
    """Set the resolution priority of an installed preset."""
    from .. import _require_specify_project
    from . import PresetManager

    project_root = _require_specify_project()
    _commands._validate_priority(priority)

    manager = PresetManager(project_root)

    # Check if preset is installed
    if not manager.registry.is_installed(preset_id):
        console.print(f"[red]Error:[/red] Preset '{preset_id}' is not installed")
        raise typer.Exit(1)

    # Get current metadata
    metadata = manager.registry.get(preset_id)
    if metadata is None or not isinstance(metadata, dict):
        console.print(
            f"[red]Error:[/red] Preset '{preset_id}' not found in registry (corrupted state)"
        )
        raise typer.Exit(1)

    from ..extensions import normalize_priority

    raw_priority = metadata.get("priority")
    # Only skip if the stored value is already a valid int equal to requested priority
    # This ensures corrupted values (e.g., "high") get repaired even when setting to default (10)
    # A bool is an int in Python (isinstance(True, int) is True), so exclude it explicitly —
    # mirroring normalize_priority's bool guard — otherwise a corrupted True/False priority
    # equals 1/0 here and is never repaired.
    if (
        isinstance(raw_priority, int)
        and not isinstance(raw_priority, bool)
        and raw_priority == priority
    ):
        console.print(
            f"[yellow]Preset '{preset_id}' already has priority {priority}[/yellow]"
        )
        raise typer.Exit(0)

    old_priority = normalize_priority(raw_priority)

    # Update priority
    manager.registry.update(preset_id, {"priority": priority})
    manager.reconcile_constitution(
        f"Failed to reconcile constitution after changing priority for preset {preset_id}"
    )

    console.print(
        f"[green]✓[/green] Preset '{preset_id}' priority changed: {old_priority} → {priority}"
    )
    console.print(
        "\n[dim]Lower priority = higher precedence in template resolution[/dim]"
    )


===== ARQUIVO: src/specify_cli/presets/command_update.py =====
"""Implementation of the ``specify preset update`` command."""

from __future__ import annotations

import os
import shlex

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from . import _commands
from ._commands import preset_app


@preset_app.command("update")
def preset_update(
    preset_id: str = typer.Argument(..., help="Installed preset ID to replace"),
    from_url: str = typer.Option(
        None,
        "--from",
        help="Install the replacement from a .zip, .tar.gz, or .tgz URL",
    ),
    dev: str = typer.Option(
        None,
        "--dev",
        help="Install the replacement from a local directory (development mode)",
    ),
    priority: int = typer.Option(
        10,
        "--priority",
        help="Resolution priority for the replacement (default 10)",
    ),
):
    """Replace an installed preset using the normal remove and add flows."""
    from .. import _require_specify_project
    from . import PresetManager

    if from_url is not None and dev is not None:
        console.print("[red]Error:[/red] --from and --dev are mutually exclusive")
        raise typer.Exit(1)
    if from_url == "":
        console.print("[red]Error:[/red] --from must not be empty")
        raise typer.Exit(1)
    if dev == "":
        console.print("[red]Error:[/red] --dev must not be empty")
        raise typer.Exit(1)

    _commands._validate_priority(priority)

    project_root = _require_specify_project()
    manager = PresetManager(project_root)
    if not manager.registry.is_installed(preset_id):
        console.print(f"[red]Error:[/red] Preset '{preset_id}' is not installed")
        raise typer.Exit(1)

    _commands.preset_remove(preset_id)

    retry_args = ["specify", "preset", "add"]
    retry_options = []
    if from_url is not None:
        retry_options.extend(["--from", from_url])
    if dev is not None:
        retry_options.extend(["--dev", dev])
    retry_options.extend(["--priority", str(priority)])
    if preset_id.startswith("-"):
        retry_args.extend([*retry_options, "--", preset_id])
    else:
        retry_args.extend([preset_id, *retry_options])

    def report_add_failure() -> None:
        if os.name == "nt":
            retry_label = "Retry in PowerShell: "
            rendered_args = _commands._render_powershell_argv(retry_args)
        else:
            retry_label = "Retry with: "
            rendered_args = shlex.join(retry_args)
        console.print(
            "[red]Error:[/red] Preset update failed; the previous preset was removed."
        )
        console.print(
            f"{retry_label}[cyan]{_escape_markup(rendered_args)}[/cyan]",
            soft_wrap=True,
        )

    try:
        _commands.preset_add(
            preset_id=preset_id,
            from_url=from_url,
            dev=dev,
            priority=priority,
        )
    except typer.Exit as error:
        report_add_failure()
        raise typer.Exit(error.exit_code or 1)
    except Exception as error:
        console.print(f"[red]Error:[/red] {_escape_markup(str(error))}")
        report_add_failure()
        raise typer.Exit(1)


===== ARQUIVO: src/specify_cli/bundles/__init__.py =====
"""Spec Kit bundler — importable, Typer-free logic for the ``specify bundle`` group.

This package holds the models, services, and helpers behind the ``specify bundle``
subcommand. It is intentionally free of any Typer/CLI imports so the orchestration
logic can be unit-tested independently of the command surface (Constitution
Principle I). The CLI wiring lives in ``specify_cli.bundles._commands`` and adjacent
``command_*.py`` modules.
"""
from __future__ import annotations

__all__ = ["BundlerError"]


class BundlerError(Exception):
    """Base class for all actionable bundler errors.

    Carrying a clean message lets the CLI layer print a single, user-facing line
    on stderr and exit non-zero without leaking a traceback (Constitution
    Principle V — explicit, actionable errors).
    """


===== ARQUIVO: src/specify_cli/bundles/_commands.py =====
"""Shared infrastructure and registration for ``specify bundle`` commands.

Command handlers live in ``command_*.py`` modules. The nested ``catalog``
namespace registers through ``bundles.catalog``; domain behavior remains in
Typer-free modules in this package.
"""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING

import typer
from rich.markup import escape as _escape_markup

from .._console import err_console
from . import BundlerError
from .project import active_integration
from .records import load_records

if TYPE_CHECKING:
    from .installer import InstallResult

bundle_app = typer.Typer(
    name="bundle",
    help="Discover, install, and author Spec Kit bundles",
    add_completion=False,
)


def _fail(message: str, *, as_json: bool = False) -> None:
    """Print an actionable error to stderr and exit non-zero."""
    if as_json:
        import json

        typer.echo(json.dumps({"error": message}, ensure_ascii=False), err=True)
        raise typer.Exit(code=1)
    # Use the stderr console so the error never lands on stdout, which under
    # ``--json`` carries the machine-readable payload and must stay parseable.
    # Escape the message: every caller passes ``str(exc)`` from a BundlerError
    # that interpolates untrusted data (a CLI argument, a catalog url, a
    # bundle.yml field), so a '[...]' in it would be parsed as a Rich style tag
    # -- silently swallowing the text, or raising MarkupError on an unbalanced
    # closer and replacing the whole message with a traceback.
    err_console.print(f"[red]Error:[/red] {_escape_markup(message)}", style=None)
    raise typer.Exit(code=1)


def _fail_with_notes(exc: BaseException) -> None:
    """Exit with the original error first, then any recovery notes."""
    notes = [str(note) for note in getattr(exc, "__notes__", ())]
    message = str(exc) if not notes else f"{exc}\n" + "\n".join(notes)
    _fail(message)


def _render_install_warnings(result: InstallResult) -> None:
    for warning in result.warnings:
        err_console.print(f"[yellow]Warning:[/yellow] {_escape_markup(warning.message)}")


def _user_config_dir() -> Path:
    # User-scope Spec Kit config lives under ~/.specify (same convention as
    # auth.json, extension/preset catalogs). Passing this through to the source
    # stack is what makes the documented project > user > built-in precedence
    # reachable from the CLI.
    return Path.home() / ".specify"


def _build_stack(project_root: Path, *, offline: bool):
    from .adapters import make_catalog_fetcher
    from .catalog_stack import CatalogStack

    fetcher = make_catalog_fetcher(allow_network=not offline)
    return CatalogStack.load(project_root, fetcher, user_config_dir=_user_config_dir())


def _speckit_version() -> str:
    from .._assets import get_speckit_version

    return get_speckit_version()


def _trust_level(verified: bool) -> str:
    """Trust framing for a catalog entry (FR-010): org-curated vs community."""
    return "verified" if verified else "community"


def _trust_badge(verified: bool) -> str:
    return "[green]✔ verified[/green]" if verified else "[yellow]community[/yellow]"


def _default_script_type() -> str:
    """OS-appropriate default script flavor (FR-013)."""
    import os

    return "ps" if os.name == "nt" else "sh"


def _run_init(integration: str, *, script_type: str, offline: bool = False) -> None:
    """Idempotently scaffold a Spec Kit project here via the existing ``init`` machinery.

    Reuses the real ``specify init`` command callback in-process (Principle I)
    with ``--here --force`` so it is non-interactive and merges into the current
    directory.
    """
    from .. import app

    init_cb = next(
        c.callback
        for c in app.registered_commands
        if c.callback and c.callback.__name__ == "init"
    )
    try:
        init_cb(
            project_name=None,
            script_type=script_type,
            ignore_agent_tools=True,
            here=True,
            force=True,
            allow_symlinks=False,
            skip_tls=False,
            debug=False,
            github_token=None,
            offline=offline,
            preset=None,
            integration=integration,
            integration_options=None,
            extensions=None,
            trust_extension_urls=False,
        )
    except typer.Exit as exc:
        if exc.exit_code:
            raise BundlerError(
                f"Failed to initialize a Spec Kit project (integration '{integration}')."
            ) from exc


def _resolve_init_integration(override: str | None, manifest) -> str:
    """Precedence (FR-013): explicit override → bundle-declared → default."""
    from .._agent_config import resolve_default_init_integration

    if override:
        return override
    if manifest is not None and manifest.integration is not None:
        return manifest.integration.id
    return resolve_default_init_integration()


def _expand_manifest(
    project_root: Path,
    manifest,
    *,
    offline: bool,
    stack=None,
    download,
):
    """Expand referenced bundles through the effective catalog stack.

    Flat manifests deliberately bypass stack construction: local bundles with
    no references must retain their existing offline, no-network behavior.
    ``download`` is supplied by the calling command so its established
    monkeypatch point also controls referenced-manifest downloads.
    """
    from .expansion import ExpandedManifest, expand_manifest

    if not manifest.bundles:
        return ExpandedManifest.flat(manifest)
    from .sources import CatalogBundleLoader

    if stack is None:
        stack = _build_stack(project_root, offline=offline)
    loader = CatalogBundleLoader(stack, offline=offline, download=download)
    return expand_manifest(manifest, loader)


def _bundle_overlaps(
    project_root: Path,
    manifest,
    *,
    offline: bool,
    components=None,
) -> list[str]:
    """Return informational overlaps between *manifest* and installed bundles."""
    if manifest is None:
        return []
    try:
        from .conflict import detect_conflicts

        report = detect_conflicts(
            manifest,
            active_integration(project_root),
            load_records(project_root),
            components=components,
        )
        return [*report.overlaps, *report.version_clashes]
    except BundlerError:
        return []


def register(app: typer.Typer) -> None:
    """Attach the bundle command group to the root Typer app."""
    from .catalog import register as register_catalog

    register_catalog(bundle_app)

    # isort: off
    from . import command_search  # noqa: F401 — registers handler via decorator
    from . import command_info  # noqa: F401 — registers handler via decorator
    from . import command_list  # noqa: F401 — registers handler via decorator
    from . import command_install  # noqa: F401 — registers handler via decorator
    from . import command_add  # noqa: F401 — registers handler via decorator
    from . import command_update  # noqa: F401 — registers handler via decorator
    from . import command_remove  # noqa: F401 — registers handler via decorator
    from . import command_validate  # noqa: F401 — registers handler via decorator
    from . import command_build  # noqa: F401 — registers handler via decorator
    from . import command_init  # noqa: F401 — registers handler via decorator
    # isort: on

    app.add_typer(bundle_app, name="bundle")


===== ARQUIVO: src/specify_cli/bundles/adapters.py =====
"""Concrete adapters: catalog fetching and primitive installation.

These wire the bundler's injectable seams to the real environment:

* :func:`make_catalog_fetcher` returns an offline-first fetcher that reads
  built-in catalogs and local/pinned file URLs without network, and falls back
  to a timeout-bounded HTTP GET only for ``http(s)://`` sources.
* :class:`DefaultPrimitiveInstaller` dispatches component install/remove to the
  existing Spec Kit primitive machinery in-process.
"""
from __future__ import annotations

import http.client
import re
import ssl
import urllib.error
import warnings
from pathlib import Path
from typing import TYPE_CHECKING
from urllib.parse import ParseResult, urlparse
from urllib.request import url2pathname

from .._assets import _locate_core_pack, _repo_root
from .._download_security import MAX_JSON_CATALOG_BYTES, read_response_limited
from . import BundlerError
from .catalogs import CatalogSource
from .manifest import ComponentRef
from .yamlio import loads_json

if TYPE_CHECKING:
    from .primitives import BundledPatchWarning

COMMUNITY_CATALOG_URL = (
    "https://raw.githubusercontent.com/github/spec-kit/main/"
    "bundles/catalog.community.json"
)
FIRSTPARTY_CATALOG_URL = (
    "https://raw.githubusercontent.com/github/spec-kit/main/"
    "bundles/catalog.json"
)

# Built-in catalogs are resolved directly by URL. ``builtin://default`` is the
# repository-shipped first-party bundle catalog; ``builtin://community`` is the
# community catalog. Both are fetched from the repository online and fall back
# to the packaged wheel snapshot offline so discovery works without network.
_BUILTIN_REPOSITORY_URLS: dict[str, str] = {
    "builtin://default": FIRSTPARTY_CATALOG_URL,
    "builtin://community": COMMUNITY_CATALOG_URL,
}
_BUILTIN_PACKAGED_SNAPSHOTS: dict[str, str] = {
    "builtin://default": "catalog.json",
    "builtin://community": "catalog.community.json",
}

HTTP_TIMEOUT_SECONDS = 10
_TRANSIENT_HTTP_STATUS_CODES = (408, 429)


class _CatalogUnavailable(BundlerError):
    """A built-in catalog could not be reached (transport/availability failure).

    Marks only transient fetch failures — connection/DNS errors, timeouts,
    truncated responses, and availability HTTP responses (408, 429, 5xx) — so
    the built-in catalog fallback does not swallow content or security
    validation failures (malformed JSON, oversized or non-UTF-8 bodies, unsafe
    redirects, TLS certificate verification failures, other HTTP 4xx).
    """


# Windows absolute paths like ``C:\catalog.json`` parse with a single-letter
# ``scheme`` under urlparse; treat them as local files rather than URLs.
_WINDOWS_DRIVE_RE = re.compile(r"^[A-Za-z]:[\\/]")


def _is_windows_drive_path(url: str) -> bool:
    return bool(_WINDOWS_DRIVE_RE.match(url))


def _file_url_to_path(parsed: ParseResult) -> Path:
    """Convert a ``file://`` URL to a local path.

    Uses ``url2pathname`` for percent-decoding and OS-correct separators, and
    preserves ``netloc`` so UNC paths (``file://server/share``) and Windows
    drive URLs (``file:///C:/x``) resolve correctly instead of dropping host
    or producing ``/C:/x``.
    """
    netloc = parsed.netloc
    if netloc and netloc.lower() != "localhost":
        # UNC share: file://server/share/... -> \\server\share\...
        return Path(url2pathname(f"//{netloc}{parsed.path}"))
    return Path(url2pathname(parsed.path))


def _validate_remote_url(source_id: str, url: str) -> None:
    """Restrict remote catalogs to HTTPS with a host, including localhost.

    Mirrors ``specify_cli.catalogs`` URL validation to avoid MITM/downgrade
    issues before any network call.
    """
    # A malformed authority (e.g. an unclosed IPv6 bracket ``https://[::1``)
    # makes urlparse / hostname access raise ValueError. This function's
    # contract is to raise BundlerError for a bad URL, so surface that as a
    # clean error rather than leaking a raw ValueError to the caller.
    try:
        parsed = urlparse(url)
        hostname = parsed.hostname
        # Accessing ``port`` performs urllib's syntax/range validation.
        _ = parsed.port
    except ValueError:
        raise BundlerError(
            f"Catalog '{source_id}' URL is malformed: {url}"
        ) from None
    if parsed.scheme != "https":
        raise BundlerError(
            f"Catalog '{source_id}' URL must use HTTPS (got {parsed.scheme}://)."
        )
    # Check hostname, not netloc: netloc is truthy for host-less URLs like
    # "https://:8080" or "https://user@...", so requiring netloc would let
    # those through even though they carry no host. hostname is None in those
    # cases. Mirrors the fix in ``specify_cli.catalogs`` (#3210).
    if not hostname:
        raise BundlerError(
            f"Catalog '{source_id}' URL must be a valid URL with a host: {url}"
        )


def _load_packaged_catalog(filename: str) -> dict:
    """Load a packaged bundle catalog snapshot from the wheel or repo root."""
    core_pack = _locate_core_pack()
    path = (
        core_pack / "bundles" / filename
        if core_pack is not None
        else _repo_root() / "bundles" / filename
    )
    if not path.is_file():
        raise BundlerError(f"Bundled catalog not found: {path}")
    return loads_json(path.read_text(encoding="utf-8"), origin=str(path))


def make_catalog_fetcher(*, allow_network: bool = True):
    """Return a fetcher callable suitable for :class:`CatalogStack`.

    When *allow_network* is False, ``http(s)://`` sources raise instead of
    touching the network (used by offline tests and ``--offline`` flows).
    """

    def fetch(source: CatalogSource) -> dict:
        url = source.url
        try:
            parsed = urlparse(url)
            # Keep malformed authorities and ports inside the BundlerError
            # contract even when a config file was edited by hand.
            _ = parsed.port
        except ValueError:
            raise BundlerError(
                f"Catalog {source.id!r} URL is malformed: {url!r}"
            ) from None
        scheme = parsed.scheme.lower()

        if source.is_builtin:
            repository_url = _BUILTIN_REPOSITORY_URLS.get(url)
            if repository_url is None:
                raise BundlerError(f"Unknown built-in catalog '{url}'.")
            snapshot_name = _BUILTIN_PACKAGED_SNAPSHOTS[url]
            if allow_network:
                try:
                    return _http_get_json(source.id, repository_url)
                except _CatalogUnavailable as exc:
                    # Built-in catalogs remain usable when the repository is
                    # temporarily unavailable; the packaged snapshot is the
                    # authoritative offline fallback. Only transient fetch
                    # failures take this path -- content/security validation
                    # errors propagate so a malformed response is never masked.
                    warnings.warn(
                        f"Built-in catalog '{url}' is unavailable ({exc}); "
                        "using the packaged snapshot.",
                        UserWarning,
                        stacklevel=2,
                    )
                    try:
                        return _load_packaged_catalog(snapshot_name)
                    except BundlerError as snapshot_exc:
                        raise snapshot_exc from exc
            return _load_packaged_catalog(snapshot_name)

        if scheme == "file":
            path = _file_url_to_path(parsed)
            try:
                return loads_json(path.read_text(encoding="utf-8"), origin=str(path))
            except FileNotFoundError:
                raise BundlerError(f"Catalog file not found: {path}") from None
            except (OSError, UnicodeError) as exc:
                raise BundlerError(f"Could not read {path}: {exc}") from exc

        if scheme == "" or _is_windows_drive_path(url):
            path = Path(url)
            try:
                return loads_json(path.read_text(encoding="utf-8"), origin=str(path))
            except FileNotFoundError:
                raise BundlerError(f"Catalog file not found: {path}") from None
            except (OSError, UnicodeError) as exc:
                raise BundlerError(f"Could not read {path}: {exc}") from exc

        if scheme in ("http", "https"):
            if not allow_network:
                raise BundlerError(
                    f"Network access disabled; cannot fetch catalog '{source.id}' "
                    f"from {url}."
                )
            _validate_remote_url(source.id, url)
            return _http_get_json(source.id, url)

        raise BundlerError(f"Unsupported catalog URL scheme: {url}")

    return fetch


def _http_get_json(source_id: str, url: str) -> dict:
    """Fetch catalog JSON over HTTP(S) via the shared authenticated client.

    Routing through :func:`specify_cli.authentication.http.open_url` gives
    ``auth.json`` token support and strips the ``Authorization`` header when a
    redirect leaves the entry's trusted hosts or downgrades the scheme. We also
    reject any redirect that leaves HTTPS (the ``redirect_validator`` runs
    *before* each hop) and re-validate the final URL after redirects, so the
    HTTPS/host guarantee from ``_validate_remote_url`` is preserved end to end
    rather than only on the initial URL.
    """
    from ..authentication.github import GitHubCliAuthError
    from ..authentication.http import URLPolicyError, open_url

    def _validate_redirect(_old_url: str, new_url: str) -> None:
        _validate_remote_url(source_id, new_url)

    try:
        with open_url(
            url,
            timeout=HTTP_TIMEOUT_SECONDS,
            redirect_validator=_validate_redirect,
        ) as response:
            final_url = response.geturl()
            _validate_remote_url(source_id, final_url)
            raw = read_response_limited(
                response,
                max_bytes=MAX_JSON_CATALOG_BYTES,
                error_type=BundlerError,
                label=f"bundle catalog '{source_id}'",
            ).decode("utf-8")
    except BundlerError:
        # Size limits, redirect/URL validation: content or security failures,
        # never transient -- must not be downgraded to availability.
        raise
    except ssl.SSLCertVerificationError as exc:
        # TLS certificate verification is a security check, not a transient
        # availability failure: never mask it with the packaged snapshot. Some
        # call paths raise this directly (it subclasses OSError).
        raise BundlerError(
            f"Failed to fetch catalog from {url}: {exc}"
        ) from exc
    except (GitHubCliAuthError, URLPolicyError) as exc:
        # Authentication and URL-policy failures are definitive, not
        # transient catalog unavailability.
        raise BundlerError(
            f"Failed to fetch catalog from {url}: {exc}"
        ) from exc
    except urllib.error.HTTPError as exc:
        # urllib raises HTTPError for any non-2xx status; only transient
        # server-side availability responses (408, 429, 5xx) fall back to the
        # snapshot. Any other 4xx (404, 403, ...) is definitive and must
        # surface as a hard error.
        try:
            if exc.code in _TRANSIENT_HTTP_STATUS_CODES or exc.code >= 500:
                raise _CatalogUnavailable(
                    f"Failed to fetch catalog from {url}: HTTP {exc.code} {exc.reason}"
                ) from exc
            raise BundlerError(
                f"Failed to fetch catalog from {url}: HTTP {exc.code} {exc.reason}"
            ) from exc
        finally:
            exc.close()
    except urllib.error.URLError as exc:
        # urllib wraps a TLS handshake failure as URLError(reason=<ssl error>);
        # a certificate-verification failure is a security failure, not a
        # transient availability problem, so it must not use the snapshot.
        if isinstance(exc.reason, ssl.SSLCertVerificationError):
            raise BundlerError(
                f"Failed to fetch catalog from {url}: {exc.reason}"
            ) from exc
        raise _CatalogUnavailable(
            f"Failed to fetch catalog from {url}: {exc.reason}"
        ) from exc
    except (TimeoutError, OSError) as exc:
        # socket.timeout is TimeoutError; OSError covers connection resets and
        # other low-level transport failures not wrapped in URLError.
        raise _CatalogUnavailable(
            f"Failed to fetch catalog from {url}: {exc}"
        ) from exc
    except http.client.IncompleteRead as exc:
        # A chunked response truncated mid-read is a transport failure, not a
        # definitive or content error, so it should use the packaged snapshot.
        raise _CatalogUnavailable(
            f"Failed to fetch catalog from {url}: incomplete read ({exc})"
        ) from exc
    except UnicodeDecodeError as exc:
        # A non-UTF-8 body is a malformed response, not an availability issue.
        raise BundlerError(
            f"Failed to fetch catalog from {url}: response was not valid UTF-8 ({exc})"
        ) from exc
    except Exception as exc:
        raise BundlerError(f"Failed to fetch catalog from {url}: {exc}") from exc
    return loads_json(raw, origin=final_url)


class DefaultPrimitiveInstaller:
    """Dispatch component install/remove to existing primitive machinery.

    This adapter is intentionally thin: it owns no install logic of its own,
    delegating entirely to the per-primitive managers so the bundler honours
    Principle I (no duplicated primitive logic).

    *allow_network* mirrors the bundle command's ``--offline`` flag: when False,
    component kinds that can only be sourced from a remote catalog refuse rather
    than touching the network. Bundled presets/extensions still install offline.
    """

    def __init__(self, *, allow_network: bool = True) -> None:
        self._allow_network = allow_network

    def is_installed(self, project_root: Path, component: ComponentRef) -> bool:
        manager = self._manager_for(component, project_root)
        return manager.is_installed(component)

    def installed_version(
        self, project_root: Path, component: ComponentRef
    ) -> str | None:
        manager = self._manager_for(component, project_root)
        return manager.installed_version(component)

    def bundled_patch_warning(
        self, component: ComponentRef, actual: str,
    ) -> BundledPatchWarning | None:
        from .primitives import _bundled_component_version, _bundled_pin_warning
        from .versioning import is_newer_patch, same_version

        packaged = _bundled_component_version(component)
        if (
            component.version
            and packaged
            and same_version(actual, packaged)
            and is_newer_patch(actual, component.version)
        ):
            return _bundled_pin_warning(component.kind[:-1].capitalize(), component, actual)
        return None

    def validate_source(self, project_root: Path, component: ComponentRef) -> None:
        if not self._allow_network:
            raise BundlerError(
                f"Cannot verify catalog source '{component.source}' for "
                f"{component.kind[:-1]} '{component.id}' offline; "
                "re-run without --offline."
            )
        from .references import _resolved_in_catalog

        result = _resolved_in_catalog(project_root, component)
        if result is True:
            return
        if result is None:
            detail = "catalog unreachable"
        elif result is False:
            detail = "the winning install-allowed catalog has no matching release"
        else:
            detail = result
        raise BundlerError(
            f"Cannot verify {component.kind[:-1]} '{component.id}' at "
            f"{component.version or 'current'} from catalog "
            f"'{component.source}': {detail}."
        )

    def install(
        self, project_root: Path, component: ComponentRef,
    ) -> BundledPatchWarning | None:
        manager = self._manager_for(component, project_root)
        return manager.install(component)

    def refresh(
        self, project_root: Path, component: ComponentRef,
    ) -> BundledPatchWarning | None:
        manager = self._manager_for(component, project_root)
        return manager.refresh(component)

    def remove(self, project_root: Path, component: ComponentRef) -> None:
        manager = self._manager_for(component, project_root)
        manager.remove(component)

    def _manager_for(self, component: ComponentRef, project_root: Path):
        # Lazy import to avoid import cycles and keep startup cheap (Principle IV).
        from .primitives import primitive_manager

        return primitive_manager(
            component.kind, project_root, allow_network=self._allow_network
        )


===== ARQUIVO: src/specify_cli/bundles/catalog/__init__.py =====
"""Registration for the nested ``specify bundle catalog`` command group."""

from __future__ import annotations

import typer

catalog_app = typer.Typer(
    name="catalog",
    help="Manage bundle catalog sources",
    add_completion=False,
)


def register(app: typer.Typer) -> None:
    """Attach the catalog command group to the bundle Typer app."""
    from . import command_list  # noqa: F401 — registers handler via decorator
    from . import command_add  # noqa: F401 — registers handler via decorator
    from . import command_remove  # noqa: F401 — registers handler via decorator

    app.add_typer(catalog_app, name="catalog")


===== ARQUIVO: src/specify_cli/bundles/catalog/command_add.py =====
"""Implementation of ``specify bundle catalog add``."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from ..._console import console
from .. import BundlerError
from .._commands import _fail
from ..project import require_project_root
from . import catalog_app


@catalog_app.command("add")
def catalog_add(
    url: str = typer.Argument(..., help="Catalog URL"),
    policy: str = typer.Option(
        "install-allowed", "--policy", help="install-allowed | discovery-only"
    ),
    priority: int = typer.Option(
        10, "--priority", help="Source priority (lower = higher)"
    ),
    source_id: str = typer.Option(None, "--id", help="Explicit source id"),
) -> None:
    """Register a project-scoped catalog source and persist it."""
    try:
        project_root = require_project_root()
        from ..catalog_config import add_source

        source, status = add_source(
            project_root, url, policy=policy, priority=priority, source_id=source_id
        )
    except BundlerError as exc:
        _fail(str(exc))
        return

    safe_id = _escape_markup(str(source.id))
    if status == "unchanged":
        console.print(
            f"[green]✓[/green] Catalog '{safe_id}' already configured "
            f"(priority {source.priority}, {source.install_policy.value})."
        )
    else:
        console.print(
            f"[green]✓[/green] Added catalog '{safe_id}' "
            f"(priority {source.priority}, {source.install_policy.value})."
        )


===== ARQUIVO: src/specify_cli/bundles/catalog/command_list.py =====
"""Implementation of ``specify bundle catalog list``."""

from __future__ import annotations

from rich.markup import escape as _escape_markup

from ..._console import console
from .. import BundlerError
from .._commands import _fail, _user_config_dir
from ..project import require_project_root
from . import catalog_app


@catalog_app.command("list")
def catalog_list() -> None:
    """Print the active, priority-ordered catalog stack with scope and policy."""
    try:
        project_root = require_project_root()
        from ..catalogs import Scope, load_source_stack

        sources = load_source_stack(project_root, user_config_dir=_user_config_dir())
    except BundlerError as exc:
        _fail(str(exc))
        return

    console.print(
        "\n[bold cyan]Catalog stack[/bold cyan] (highest precedence first):\n"
    )
    only_builtin = all(s.scope == Scope.BUILTIN for s in sources)
    for source in sources:
        console.print(
            f"  [bold]{_escape_markup(str(source.id))}[/bold]  "
            f"priority={source.priority}  "
            f"policy={source.install_policy.value}  scope={source.scope.value}"
        )
        console.print(f"    [dim]{_escape_markup(str(source.url))}[/dim]")
    if only_builtin:
        console.print("\n[dim]Using the built-in default stack.[/dim]")


===== ARQUIVO: src/specify_cli/bundles/catalog/command_remove.py =====
"""Implementation of ``specify bundle catalog remove``."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from ..._console import console
from .. import BundlerError
from .._commands import _fail
from ..project import require_project_root
from . import catalog_app


@catalog_app.command("remove")
def catalog_remove(
    id_or_url: str = typer.Argument(..., help="Source id or url to remove"),
) -> None:
    """Remove a project-scoped catalog source (built-in defaults can't be deleted)."""
    try:
        project_root = require_project_root()
        from ..catalog_config import remove_source

        removed = remove_source(project_root, id_or_url)
    except BundlerError as exc:
        _fail(str(exc))
        return

    console.print(
        f"[green]✓[/green] Removed catalog source '{_escape_markup(str(removed))}'."
    )


===== ARQUIVO: src/specify_cli/bundles/catalog_config.py =====
"""Persistence for the project-scoped catalog config (``.specify/bundle-catalogs.yml``).

Only project scope is writable; built-in defaults are never deleted (they can be
overridden by adding a same-id source). The on-disk shape mirrors
``bundle-catalog.schema.md``: ``{schema_version, catalogs: [{id,url,priority,install_policy}]}``.
"""
from __future__ import annotations

from pathlib import Path
from urllib.parse import urlparse
import re

from . import BundlerError
from .yamlio import dump_yaml, ensure_within, load_yaml
from .catalogs import (
    CONFIG_FILENAME,
    CONFIG_SCHEMA_VERSION,
    BUILTIN_DEFAULT_STACK,
    CatalogSource,
    InstallPolicy,
    Scope,
)

_BUILTIN_IDS = {raw["id"] for raw in BUILTIN_DEFAULT_STACK}

# Windows absolute paths like ``C:\catalog.json`` parse with a single-letter
# ``scheme`` under urlparse; treat them as local files rather than URLs.
_WINDOWS_DRIVE_RE = re.compile(r"^[A-Za-z]:[\\/]")


def _config_path(project_root: Path) -> Path:
    return Path(project_root) / ".specify" / CONFIG_FILENAME


def _read(project_root: Path) -> list[dict]:
    # Confine the read (parity with the write path's within= guard): refuse to
    # follow a symlinked or traversal-escaping .specify that resolves outside
    # project_root.
    path = ensure_within(project_root, _config_path(project_root))
    if not path.exists():
        return []
    # ``load_yaml`` returns ``{}`` only for an empty document and the raw parse
    # otherwise, so a non-mapping top level — a falsy ``[]``/``false``/``0``/``''``
    # or an explicit null (``load_yaml`` -> ``None``) — is caught by the isinstance
    # guard below and raised like a truthy one, staying consistent with the other
    # reader of this file (models/catalog._merge_config).
    data = load_yaml(path)
    if not isinstance(data, dict):
        raise BundlerError(
            f"Malformed catalog config at {path}: expected a mapping at the top "
            f"level, got {type(data).__name__}."
        )
    schema_version = data.get("schema_version")
    if schema_version is not None and (
        str(schema_version).strip().split(".")[0]
        != CONFIG_SCHEMA_VERSION.split(".")[0]
    ):
        raise BundlerError(
            f"Unsupported catalog config schema version "
            f"'{str(schema_version).strip()}' at {path}; this Spec Kit "
            f"understands version {CONFIG_SCHEMA_VERSION}. The file may have been "
            "written by a newer version or is corrupt."
        )
    catalogs = data.get("catalogs")
    if catalogs is None:
        return []
    if not isinstance(catalogs, list):
        raise BundlerError(
            f"Malformed catalog config at {path}: 'catalogs' must be a list, "
            f"got {type(catalogs).__name__}."
        )
    for entry in catalogs:
        if not isinstance(entry, dict):
            raise BundlerError(
                f"Malformed catalog config at {path}: each catalog entry must be "
                f"a mapping, got {type(entry).__name__}."
            )
    return list(catalogs)


def _write(project_root: Path, catalogs: list[dict]) -> None:
    payload = {"schema_version": CONFIG_SCHEMA_VERSION, "catalogs": catalogs}
    dump_yaml(_config_path(project_root), payload, within=project_root)


def _slug(value: str) -> str:
    # Lowercase so derived ids are deterministic and case-insensitive across
    # platforms (e.g. 'Team-A.json' and 'team-a.json' yield the same id),
    # keeping the case-sensitive duplicate check from admitting logical dupes.
    return "".join(ch if ch.isalnum() else "-" for ch in value.lower()).strip("-")


_REMOTE_SCHEMES = {"http", "https", "file", "builtin"}


def _is_local_path(url: str) -> bool:
    """True when *url* denotes a local filesystem path rather than a URL."""
    if _WINDOWS_DRIVE_RE.match(url):
        return True
    try:
        scheme = urlparse(url).scheme.lower()
    except ValueError:
        # Malformed URLs (e.g. an unclosed IPv6 bracket) are not local paths.
        return False
    return scheme not in _REMOTE_SCHEMES


def _canonicalize_url(url: str) -> str:
    """Make local file paths absolute so config is independent of the caller's cwd.

    Remote URLs (``http(s)://``, ``file://``, ``builtin://``) are returned
    unchanged; only bare/relative local paths are resolved to an absolute path.
    Foreign Windows drive paths stay unchanged rather than becoming POSIX paths.
    """
    if _WINDOWS_DRIVE_RE.match(url) and not Path(url).is_absolute():
        return url
    if _is_local_path(url):
        return str(Path(url).expanduser().resolve())
    return url


def _derive_id(url: str) -> str:
    parsed = urlparse(url)
    if parsed.netloc:
        # Use .hostname (not netloc.split(':')) so credentials, ports, and IPv6
        # literals (e.g. https://[2001:db8::1]/x) are handled correctly. Use the
        # full host (TLD included) so different domains sharing a second-level
        # label (example.com vs example.net) don't collide. _slug() lowercases
        # and turns separators into dashes, so 'Example.com' -> 'example-com'.
        host = parsed.hostname or ""
        path_stem = Path(parsed.path).stem if parsed.path else ""
        parts = [p for p in (_slug(host), _slug(path_stem)) if p]
        return "-".join(parts) or "catalog"
    stem = Path(parsed.path or url).stem
    return _slug(stem) or "catalog"


def add_source(
    project_root: Path,
    url: str,
    *,
    policy: str,
    priority: int,
    source_id: str | None = None,
) -> tuple[CatalogSource, str]:
    url = url.strip()
    if not url:
        raise BundlerError("A catalog url is required.")
    try:
        parsed = urlparse(url)
        # Read .hostname inside the try: a bracketed-but-invalid IPv6 authority
        # (e.g. "https://[not-an-ip]/c.json") parses cleanly under urlparse() on
        # Python < 3.14 but raises ValueError lazily on the first .hostname access
        # (the raise moved eager into urlparse() only in 3.14). Reading it here
        # keeps that ValueError inside the guard instead of leaking a raw
        # traceback past the CLI's `except BundlerError`. Reuse the value below.
        hostname = parsed.hostname
        # Accessing ``port`` performs urllib's syntax/range validation.
        _ = parsed.port
    except ValueError as exc:
        raise BundlerError(f"Invalid catalog url: '{url}'.") from exc
    if not (parsed.scheme or parsed.path):
        raise BundlerError(f"Invalid catalog url: '{url}'.")
    # Reject unsupported URL schemes (e.g. ssh://, ftp://) up front so they are
    # never silently canonicalized as local filesystem paths. Local paths that
    # merely contain a ':' but no '://' (e.g. Windows drives) are still allowed.
    if "://" in url and parsed.scheme.lower() not in _REMOTE_SCHEMES:
        raise BundlerError(
            f"Unsupported catalog url scheme '{parsed.scheme}://' in '{url}'. "
            "Use https://, file://, builtin://, or a local path."
        )
    if parsed.scheme.lower() in {"http", "https"}:
        # Mirror specify_cli.catalogs._validate_catalog_url (#3209/#3210):
        # HTTPS only, including localhost, and check hostname, not
        # netloc — netloc is truthy for host-less URLs like "https://:8080"
        # or "https://user@". Validating here keeps junk out of
        # bundle-catalogs.yml instead of failing later at fetch time.
        if parsed.scheme.lower() != "https":
            raise BundlerError(
                f"Catalog url must use HTTPS (got {parsed.scheme}://)."
            )
        if not hostname:
            raise BundlerError(f"Catalog url must be a valid URL with a host: {url}")

    url = _canonicalize_url(url)
    install_policy = InstallPolicy.parse(policy)
    requested_id = source_id.strip() if source_id is not None else ""
    resolved_id = requested_id or _derive_id(url)

    catalogs = _read(project_root)
    requested_source = CatalogSource.from_dict(
        {
            "id": resolved_id,
            "url": url,
            "priority": priority,
            "install_policy": install_policy.value,
        },
        Scope.PROJECT,
    )
    id_collision = False
    for existing in catalogs:
        existing_source = CatalogSource.from_dict(existing, Scope.PROJECT)
        if existing_source.url == requested_source.url:
            if (
                (not requested_id or existing_source.id == requested_source.id)
                and existing_source.priority == requested_source.priority
                and existing_source.install_policy is requested_source.install_policy
            ):
                return existing_source, "unchanged"
            raise BundlerError(
                f"Catalog source '{resolved_id}' (or url) already exists in this project."
            )
        if existing_source.id == requested_source.id:
            id_collision = True

    if id_collision:
        raise BundlerError(
            f"Catalog source '{resolved_id}' (or url) already exists in this project."
        )

    entry = requested_source.to_dict()
    catalogs.append(entry)
    _write(project_root, catalogs)
    return requested_source, "added"


def remove_source(project_root: Path, id_or_url: str) -> str:
    target = id_or_url.strip()
    catalogs = _read(project_root)
    # Refuse a built-in id only when there is nothing project-scoped to remove.
    # This message tells the user to "add a same-id source to override it" --
    # and once they did, the same guard refused to delete that override, so the
    # documented workflow had no way back short of hand-editing the config.
    # A project-scoped entry is the user's own file and is theirs to remove;
    # deleting it simply restores the built-in default.
    if target in _BUILTIN_IDS and not any(c.get("id") == target for c in catalogs):
        raise BundlerError(
            f"'{target}' is a built-in default source and cannot be deleted "
            "(add a same-id source to override it instead)."
        )

    # Prefer an exact id/url match.
    remaining = [c for c in catalogs if c.get("id") != target and c.get("url") != target]
    if len(remaining) == len(catalogs):
        # No exact match. add_source canonicalizes a local path to an absolute
        # url before storing, so fall back to a canonicalized-url match -- this
        # lets `remove ./cat.json` undo `add ./cat.json` (stored absolute).
        # Only as a *fallback*: _canonicalize_url treats a bare id as a local
        # path (empty scheme), so applying it unconditionally could also delete a
        # different source whose url equals the id's canonicalized path.
        canonical = _canonicalize_url(target)
        if canonical != target:
            remaining = [c for c in catalogs if c.get("url") != canonical]
    if len(remaining) == len(catalogs):
        raise BundlerError(
            f"No project-scoped catalog source matching '{target}' was found."
        )
    _write(project_root, remaining)
    return target


===== ARQUIVO: src/specify_cli/bundles/catalog_stack.py =====
"""Catalog stack: aggregate bundle entries across sources with precedence + policy.

Loads each source's catalog payload (via an injectable fetcher so tests stay
offline), then resolves a bundle id to the highest-precedence entry while
recording whether installation is permitted by that source's policy.
"""
from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Callable

from . import BundlerError
from .catalogs import (
    CatalogEntry,
    CatalogSource,
    load_catalog_payload,
    load_source_stack,
)

# A fetcher returns the raw JSON payload (a dict) for a given source.
CatalogFetcher = Callable[[CatalogSource], dict]


class BundleNotFoundError(BundlerError):
    """A bundle ID is absent from every configured catalog."""

    def __init__(self, bundle_id: str) -> None:
        super().__init__(f"Bundle '{bundle_id}' was not found in any configured catalog.")


class ReleaseNotFoundError(BundlerError):
    """A requested release is absent from the winning catalog entry."""

    def __init__(
        self,
        bundle_id: str,
        version: str,
        source_id: str,
        advertised: tuple[str, ...],
    ) -> None:
        self.bundle_id = bundle_id
        self.version = version
        self.source_id = source_id
        self.advertised = advertised
        offered = ", ".join(advertised)
        super().__init__(
            f"Bundle '{bundle_id}' has no release {version} in catalog source "
            f"'{source_id}' (advertised: {offered}). Only the "
            "highest-precedence source that lists a bundle is consulted."
        )


@dataclass
class ResolvedBundle:
    entry: CatalogEntry
    source: CatalogSource

    @property
    def install_allowed(self) -> bool:
        return self.source.install_allowed


class CatalogStack:
    def __init__(
        self,
        sources: list[CatalogSource],
        fetcher: CatalogFetcher,
    ) -> None:
        # Highest precedence (lowest priority number) first.
        self._sources = sorted(sources, key=lambda s: (s.priority, s.id))
        self._fetcher = fetcher
        self._payloads: dict[str, dict[str, CatalogEntry]] = {}

    @classmethod
    def load(
        cls,
        project_root: Path,
        fetcher: CatalogFetcher,
        user_config_dir: Path | None = None,
    ) -> "CatalogStack":
        sources = load_source_stack(project_root, user_config_dir)
        return cls(sources, fetcher)

    @property
    def sources(self) -> list[CatalogSource]:
        return list(self._sources)

    def _entries_for(self, source: CatalogSource) -> dict[str, CatalogEntry]:
        if source.id not in self._payloads:
            try:
                raw = self._fetcher(source)
            except BundlerError:
                raise
            except Exception as exc:  # noqa: BLE001 - surface as chained BundlerError
                raise BundlerError(
                    f"Failed to load catalog '{source.id}' ({source.url}): {exc}"
                ) from exc
            self._payloads[source.id] = load_catalog_payload(raw)
        return self._payloads[source.id]

    def resolve(self, bundle_id: str, version: str | None = None) -> ResolvedBundle:
        """Return the highest-precedence entry for *bundle_id* or raise."""
        from .catalog_versions import available_versions, select_release

        for source in self._sources:
            entries = self._entries_for(source)
            entry = entries.get(bundle_id)
            if entry is not None:
                selected = select_release(entry, version)
                if selected is None:
                    raise ReleaseNotFoundError(
                        bundle_id=bundle_id,
                        version=version,
                        source_id=source.id,
                        advertised=tuple(available_versions(entry)),
                    )
                return ResolvedBundle(
                    entry=selected.with_provenance(source),
                    source=source,
                )
        raise BundleNotFoundError(bundle_id)

    def search(self, query: str = "") -> list[ResolvedBundle]:
        """Return entries matching *query* (substring over id/name/role/tags/description).

        Each bundle id appears once, resolved at its highest-precedence source.
        Results are sorted by bundle id for deterministic output.
        """
        needle = query.strip().lower()
        # Resolve each id to its highest-precedence entry FIRST, then filter by
        # the query. Claiming an id only when it matches would let a lower-
        # precedence entry with the same id surface when the highest-precedence
        # one doesn't match the query — but that shadowed entry is not what
        # `resolve()`/install would use, so search would advertise a bundle
        # (name, version, author) the user can never actually get.
        resolved: dict[str, ResolvedBundle] = {}
        for source in self._sources:
            for bundle_id, entry in self._entries_for(source).items():
                if bundle_id in resolved:
                    continue
                resolved[bundle_id] = ResolvedBundle(
                    entry=entry.with_provenance(source), source=source
                )
        return [
            resolved[k]
            for k in sorted(resolved)
            if not needle or _matches(resolved[k].entry, needle)
        ]


def _matches(entry: CatalogEntry, needle: str) -> bool:
    haystack = " ".join(
        [
            entry.id,
            entry.name,
            entry.role,
            entry.description,
            " ".join(entry.tags),
        ]
    ).lower()
    return needle in haystack


===== ARQUIVO: src/specify_cli/bundles/catalog_versions.py =====
"""Exact-release validation and selection for bundle catalog entries."""

from __future__ import annotations

import re
from typing import Any

from packaging.version import InvalidVersion, Version

from .._download_security import is_https_or_localhost_http
from . import BundlerError
from .catalogs import CatalogEntry
from .versioning import is_semver

_SHA256 = re.compile(r"^[0-9a-fA-F]{64}$")
_CURRENT_ONLY = frozenset(
    {
        "version",
        "download_url",
        "sha256",
        "requires",
        "provides",
        "verified",
        "releases",
    }
)
_RESERVED = frozenset({"id", "version", "releases"})


def _raw(entry: CatalogEntry) -> dict[str, Any]:
    return entry.raw if entry.raw is not None else {}


def _release_error(entry: CatalogEntry, version: str, error: BundlerError) -> BundlerError:
    return BundlerError(f"Bundle '{entry.id}' release '{version}' has {error}")


def _validated_releases(entry: CatalogEntry) -> dict[str, dict[str, Any]]:
    """Return checked historical releases or reject an ambiguous entry."""
    raw = _raw(entry)
    if "releases" not in raw:
        return {}
    releases = raw["releases"]
    if not isinstance(releases, dict):
        raise BundlerError(f"Bundle '{entry.id}' has an invalid releases mapping.")

    current = raw.get("version")
    if not isinstance(current, str) or not current.strip():
        raise BundlerError(f"Bundle '{entry.id}' has releases but no current version.")
    if not is_semver(current):
        raise BundlerError(
            f"Bundle '{entry.id}' has an invalid current version '{current}'."
        )
    try:
        seen = {Version(current)}
    except InvalidVersion:
        raise BundlerError(
            f"Bundle '{entry.id}' has an invalid current version '{current}'."
        ) from None

    for advertised, record in releases.items():
        if not isinstance(advertised, str) or not advertised.strip():
            raise BundlerError(
                f"Bundle '{entry.id}' has an invalid release version key."
            )
        if not is_semver(advertised):
            raise BundlerError(
                f"Bundle '{entry.id}' has invalid release version '{advertised}'."
            )
        try:
            normalized = Version(advertised)
        except InvalidVersion:
            raise BundlerError(
                f"Bundle '{entry.id}' has invalid release version '{advertised}'."
            ) from None
        if normalized in seen:
            raise BundlerError(
                f"Bundle '{entry.id}' repeats release version '{advertised}'."
            )
        seen.add(normalized)
        if not isinstance(record, dict):
            raise BundlerError(
                f"Bundle '{entry.id}' release '{advertised}' must be an object."
            )
        if _RESERVED.intersection(record):
            raise BundlerError(
                f"Bundle '{entry.id}' release '{advertised}' contains reserved fields."
            )
        if (
            not isinstance(record.get("download_url"), str)
            or not record["download_url"].strip()
        ):
            raise BundlerError(
                f"Bundle '{entry.id}' release '{advertised}' needs a download_url."
            )
        if not is_https_or_localhost_http(record["download_url"]):
            raise BundlerError(
                f"Bundle '{entry.id}' release '{advertised}' has an invalid "
                "download_url."
            )
        digest = record.get("sha256")
        if isinstance(digest, str):
            digest = digest.strip()
            if digest[:7].lower() == "sha256:":
                digest = digest[7:].strip()
        if not isinstance(digest, str) or not _SHA256.fullmatch(digest):
            raise BundlerError(
                f"Bundle '{entry.id}' release '{advertised}' needs a SHA-256 digest."
            )
        for field in ("requires", "provides"):
            if field in record and not isinstance(record[field], dict):
                raise BundlerError(
                    f"Bundle '{entry.id}' release '{advertised}' has invalid {field}."
                )
        common = {key: value for key, value in raw.items() if key not in _CURRENT_ONLY}
        try:
            CatalogEntry.from_dict({**common, **record, "version": advertised})
        except BundlerError as exc:
            raise _release_error(entry, advertised, exc) from exc
    return releases


def select_release(entry: CatalogEntry, version: str | None) -> CatalogEntry | None:
    """Select an exact release from one winning catalog entry."""
    releases = _validated_releases(entry)
    current = entry.version
    if version is None or version == current:
        return entry
    try:
        requested = Version(version)
    except InvalidVersion:
        return None
    try:
        if requested == Version(current):
            return entry
    except InvalidVersion:
        # Legacy entries without history may retain older non-PEP-440 spellings.
        pass
    raw = _raw(entry)
    for advertised, record in releases.items():
        if requested == Version(advertised):
            common = {
                key: value for key, value in raw.items() if key not in _CURRENT_ONLY
            }
            return CatalogEntry.from_dict({**common, **record, "version": advertised})
    return None


def available_versions(entry: CatalogEntry) -> list[str]:
    """Return the current version, then historical releases newest first."""
    releases = _validated_releases(entry)
    if not entry.version:
        return []
    return [entry.version, *sorted(releases, key=Version, reverse=True)]


===== ARQUIVO: src/specify_cli/bundles/catalogs.py =====
"""Catalog models: source stack (priority + install policy) and catalog entries.

Mirrors ``contracts/bundle-catalog.schema.md``. The stack precedence is
project > user > built-in; install is permitted only from ``install-allowed``
sources.
"""
from __future__ import annotations

from dataclasses import dataclass, field, replace
from enum import Enum
from pathlib import Path
from typing import Any
from urllib.parse import urlparse
from . import BundlerError
from .manifest import _text
from .yamlio import ensure_within, load_yaml

CONFIG_FILENAME = "bundle-catalogs.yml"
# Supported bundle-catalogs.yml schema (major version). Both readers of the
# file — this module's _merge_config and commands_impl/catalog_config._read —
# reject an unsupported major version so a file written by a newer/incompatible
# Spec Kit fails fast instead of being parsed under the wrong assumptions.
CONFIG_SCHEMA_VERSION = "1.0"
CATALOG_SCHEMA_VERSION = "1.0"


class InstallPolicy(str, Enum):
    INSTALL_ALLOWED = "install-allowed"
    DISCOVERY_ONLY = "discovery-only"

    @classmethod
    def parse(cls, value: Any) -> "InstallPolicy":
        text = str(value or "").strip()
        for policy in cls:
            if policy.value == text:
                return policy
        raise BundlerError(
            f"Invalid install_policy '{value}' "
            f"(must be one of {[p.value for p in cls]})."
        )


class Scope(str, Enum):
    PROJECT = "project"
    USER = "user"
    BUILTIN = "built-in"


# Built-in default stack (used when no project/user config overrides it).
BUILTIN_DEFAULT_STACK: tuple[dict[str, Any], ...] = (
    {"id": "default", "url": "builtin://default", "priority": 1,
     "install_policy": InstallPolicy.INSTALL_ALLOWED.value},
    {"id": "community", "url": "builtin://community", "priority": 20,
     "install_policy": InstallPolicy.DISCOVERY_ONLY.value},
)


@dataclass(frozen=True)
class CatalogSource:
    id: str
    url: str
    priority: int
    install_policy: InstallPolicy
    scope: Scope = Scope.PROJECT

    @property
    def install_allowed(self) -> bool:
        return self.install_policy is InstallPolicy.INSTALL_ALLOWED

    @property
    def is_builtin(self) -> bool:
        """Whether this source is a ``builtin://`` catalog (packaged snapshot offline)."""
        try:
            return urlparse(self.url).scheme.lower() == "builtin"
        except ValueError:
            return False

    @classmethod
    def from_dict(cls, data: Any, scope: Scope) -> "CatalogSource":
        if not isinstance(data, dict):
            raise BundlerError("Each catalog source must be a mapping.")
        # ``_text`` rather than ``str(...get(k, ""))``: the default only covers a
        # *missing* key. A key present but null -- how YAML spells an empty field
        # (``id:`` with nothing after it) -- yields ``None``, and ``str(None)``
        # is the literal ``"None"``, which is truthy and so sailed straight past
        # the required-field guards below: a source with ``id: null`` was
        # accepted and registered under the name ``"None"``.
        source_id = _text(data.get("id"))
        url = _text(data.get("url"))
        if not source_id:
            raise BundlerError("A catalog source is missing its 'id'.")
        if not url:
            raise BundlerError(f"Catalog source '{source_id}' is missing its 'url'.")
        priority = data.get("priority")
        if priority is None:
            raise BundlerError(f"Catalog source '{source_id}' is missing its 'priority'.")
        if isinstance(priority, bool) or not isinstance(priority, (int, str)):
            raise BundlerError(
                f"Catalog source '{source_id}' has a non-integer priority: {priority!r}."
            )
        try:
            priority_int = int(priority)
        except (TypeError, ValueError):
            raise BundlerError(
                f"Catalog source '{source_id}' has a non-integer priority: {priority!r}."
            ) from None
        return cls(
            id=source_id,
            url=url,
            priority=priority_int,
            install_policy=InstallPolicy.parse(data.get("install_policy")),
            scope=scope,
        )

    def to_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "url": self.url,
            "priority": self.priority,
            "install_policy": self.install_policy.value,
        }


def _parse_tags(value: Any, entry_id: str) -> tuple[str, ...]:
    """Parse a catalog entry's ``tags`` into a tuple of strings.

    Catalogs are untrusted input: a bare string would otherwise be iterated
    character-by-character, so reject anything that is not a list/tuple, and
    reject any non-string member instead of silently coercing it.
    """
    if value is None:
        return ()
    if isinstance(value, (str, bytes)) or not isinstance(value, (list, tuple)):
        raise BundlerError(
            f"Catalog entry '{entry_id}': 'tags' must be a list of strings."
        )
    if any(not isinstance(item, str) for item in value):
        raise BundlerError(
            f"Catalog entry '{entry_id}': 'tags' must be a list of strings."
        )
    return tuple(value)


def _parse_verified(value: Any, entry_id: str) -> bool:
    """Validate a catalog entry's ``verified`` flag is a real boolean.

    ``bool("false")`` is truthy, so coercing arbitrary strings would silently
    mark untrusted entries as verified; require an actual boolean instead.
    """
    if isinstance(value, bool):
        return value
    raise BundlerError(
        f"Catalog entry '{entry_id}': 'verified' must be a boolean (true/false)."
    )


@dataclass(frozen=True)
class CatalogEntry:
    id: str
    name: str
    version: str
    role: str
    description: str
    author: str
    license: str
    download_url: str
    requires_speckit_version: str
    sha256: str | None = None
    provides: dict[str, int] = field(default_factory=dict)
    repository: str | None = None
    tags: tuple[str, ...] = ()
    verified: bool = False
    # Resolution provenance (filled in by the catalog stack at lookup time):
    source_id: str | None = None
    source_policy: InstallPolicy | None = None
    # Preserve unknown additive catalog fields for release-history materialization
    # without changing current-entry parsing.
    raw: dict[str, Any] | None = field(default=None, compare=False, repr=False)

    @classmethod
    def from_dict(cls, data: Any) -> "CatalogEntry":
        if not isinstance(data, dict):
            raise BundlerError("Each catalog entry must be a mapping.")
        # ``_text`` here too: an ``id: null`` otherwise became the literal
        # "None", which is truthy, so ``load_catalog_payload`` reported it as an
        # id MISMATCH against the mapping key rather than the accurate
        # missing-id error.
        entry_id = _text(data.get("id"))
        # `or {}` would coerce a FALSY non-mapping (0, '', False, []) to {} before
        # the isinstance guard, silently accepting a corrupt catalog entry; only
        # an absent/None value means "not present".
        requires = data.get("requires")
        if requires is None:
            requires = {}
        elif not isinstance(requires, dict):
            raise BundlerError(
                f"Catalog entry '{entry_id or '<unknown>'}': 'requires' must be a "
                "mapping when present."
            )
        provides_raw = data.get("provides")
        if provides_raw is None:
            provides_raw = {}
        elif not isinstance(provides_raw, dict):
            raise BundlerError(
                f"Catalog entry '{entry_id or '<unknown>'}': 'provides' must be a "
                "mapping when present."
            )
        return cls(
            id=entry_id,
            # See the note in ``CatalogSource.from_dict``: an explicitly null
            # field must read as empty, not as the literal string "None".
            name=_text(data.get("name")),
            version=_text(data.get("version")),
            role=_text(data.get("role")),
            description=_text(data.get("description")),
            author=_text(data.get("author")),
            license=_text(data.get("license")),
            download_url=_text(data.get("download_url")),
            requires_speckit_version=_text(requires.get("speckit_version")),
            sha256=(
                None
                if data.get("sha256") is None
                else str(data["sha256"]).strip()
            ),
            provides=dict(provides_raw),
            repository=(str(data["repository"]) if data.get("repository") else None),
            tags=_parse_tags(data.get("tags"), entry_id),
            verified=_parse_verified(data.get("verified", False), entry_id),
            raw=dict(data),
        )

    def with_provenance(self, source: CatalogSource) -> "CatalogEntry":
        return replace(
            self,
            source_id=source.id,
            source_policy=source.install_policy,
        )


def load_catalog_payload(data: Any) -> dict[str, CatalogEntry]:
    """Parse a catalog JSON payload into ``{bundle_id: CatalogEntry}``."""
    if not isinstance(data, dict):
        raise BundlerError("Catalog payload must be a JSON object.")
    schema_version = data.get("schema_version")
    if schema_version is not None and (
        str(schema_version).strip().split(".")[0]
        != CATALOG_SCHEMA_VERSION.split(".")[0]
    ):
        raise BundlerError(
            f"Unsupported catalog schema version "
            f"'{str(schema_version).strip()}'; this Spec Kit understands "
            f"version {CATALOG_SCHEMA_VERSION}."
        )
    bundles_raw = data.get("bundles")
    if not isinstance(bundles_raw, dict):
        raise BundlerError("Catalog payload is missing a 'bundles' object.")
    entries: dict[str, CatalogEntry] = {}
    # Function-local import avoids the catalogs -> catalog_versions import cycle.
    from .catalog_versions import _validated_releases

    for bundle_id, entry_raw in bundles_raw.items():
        key = str(bundle_id)
        entry = CatalogEntry.from_dict(entry_raw)
        # The enclosing key is the authoritative bundle id used by
        # search/resolve/install. Reject entries whose own ``id`` is missing or
        # disagrees with the key, so a malformed or malicious catalog can't list
        # an id that resolves to a different (or no) bundle.
        if not entry.id:
            raise BundlerError(
                f"Catalog entry for '{key}' is missing its 'id' field."
            )
        if entry.id != key:
            raise BundlerError(
                f"Catalog entry id mismatch: key '{key}' != entry id "
                f"'{entry.id}'."
            )
        _validated_releases(entry)
        entries[key] = entry
    return entries


def load_source_stack(project_root: Path, user_config_dir: Path | None = None) -> list[CatalogSource]:
    """Build the effective, priority-sorted source stack (project > user > built-in).

    A source id present at a higher-precedence scope overrides the same id at a
    lower scope. The built-in default stack is always the fallback.
    """
    by_id: dict[str, CatalogSource] = {}

    # Lowest precedence first; later writes override earlier ones for the same id.
    for raw in BUILTIN_DEFAULT_STACK:
        src = CatalogSource.from_dict(raw, Scope.BUILTIN)
        by_id[src.id] = src

    if user_config_dir is not None:
        _merge_config(by_id, Path(user_config_dir) / CONFIG_FILENAME, Scope.USER)

    # Confine the project-scoped read: refuse a symlinked .specify/ that
    # resolves outside the project root (consistent with other guarded reads).
    project_config = Path(project_root) / ".specify" / CONFIG_FILENAME
    if project_config.exists():
        ensure_within(project_root, project_config)
    _merge_config(by_id, project_config, Scope.PROJECT)

    return sorted(by_id.values(), key=lambda s: (s.priority, s.id))


def _merge_config(by_id: dict[str, CatalogSource], config_path: Path, scope: Scope) -> None:
    if not config_path.exists():
        return
    # ``load_yaml`` returns ``{}`` only for an empty document and the raw parse
    # otherwise, so a non-mapping top level (a YAML list or scalar, including
    # the falsy ``[]``/``false``/``0``/``''``) is caught here and raised —
    # matching the sibling reader commands_impl/catalog_config._read. #3623
    # aligned the inner non-list ``catalogs`` value between the two readers.
    data = load_yaml(config_path)
    if not isinstance(data, dict):
        raise BundlerError(
            f"Malformed catalog config at {config_path}: expected a mapping at "
            f"the top level, got {type(data).__name__}."
        )
    # Reject an unsupported major schema version, matching the sibling reader
    # commands_impl/catalog_config._read. Without this, a file written by a
    # newer/incompatible Spec Kit was silently parsed under v1 assumptions on
    # the resolution path (bundle search/install), while the other reader
    # rejected it — the two readers disagreed. An absent schema_version stays
    # valid (backward compatible with configs that omit it).
    schema_version = data.get("schema_version")
    if schema_version is not None and (
        str(schema_version).strip().split(".")[0]
        != CONFIG_SCHEMA_VERSION.split(".")[0]
    ):
        raise BundlerError(
            f"Unsupported catalog config schema version "
            f"'{str(schema_version).strip()}' at {config_path}; this Spec Kit "
            f"understands version {CONFIG_SCHEMA_VERSION}. The file may have been "
            "written by a newer version or is corrupt."
        )
    catalogs = data.get("catalogs")
    if catalogs is None:
        return
    if not isinstance(catalogs, list):
        # Treat only an absent/``None`` ``catalogs`` as "nothing to merge"; any
        # other non-list value (``catalogs: 5``, ``false``, ``0``, ``''``,
        # ``{}``) is a malformed config and must raise, not be silently skipped
        # by a falsy check. Otherwise a truthy scalar would raise a raw
        # ``TypeError: 'int' object is not iterable`` from the loop below, while
        # falsy non-lists would be swallowed. Report the same actionable
        # BundlerError the sibling reader of this file raises
        # (commands_impl/catalog_config.py) so both readers of
        # bundle-catalogs.yml agree. An empty list stays valid (loop is a no-op).
        raise BundlerError(
            f"Malformed catalog config at {config_path}: 'catalogs' must be a "
            f"list, got {type(catalogs).__name__}."
        )
    for raw in catalogs:
        src = CatalogSource.from_dict(raw, scope)
        by_id[src.id] = src


===== ARQUIVO: src/specify_cli/bundles/command_add.py =====
"""Implementation of ``specify bundle add``."""

from __future__ import annotations

import typer

from ._commands import bundle_app
from .command_install import bundle_install


@bundle_app.command("add")
def bundle_add(
    bundle_id: str = typer.Argument(
        ...,
        help="Bundle id (from the catalog stack) or a local path to a .zip "
        "artifact, bundle directory, or bundle.yml",
    ),
    integration: str = typer.Option(None, "--integration", help="Override integration"),
    offline: bool = typer.Option(False, "--offline", help="Do not access the network"),
    refresh: bool = typer.Option(
        False,
        "--refresh",
        help="Refresh owned components from this bundle source",
    ),
    version: str | None = typer.Option(
        None,
        "--version",
        help="Install an exact bundle release from the catalog",
    ),
) -> None:
    """Install a bundle's full component set (alias for install)."""
    bundle_install(
        bundle_id=bundle_id,
        integration=integration,
        offline=offline,
        refresh=refresh,
        version=version,
    )


===== ARQUIVO: src/specify_cli/bundles/command_build.py =====
"""Implementation of ``specify bundle build``."""

from __future__ import annotations

from pathlib import Path

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from . import BundlerError
from ._commands import _fail, bundle_app


@bundle_app.command("build")
def bundle_build(
    path: Path = typer.Option(None, "--path", help="Bundle directory (default: cwd)"),
    output: Path = typer.Option(
        None, "--output", help="Output directory for the artifact"
    ),
) -> None:
    """Produce a single versioned distributable artifact (.zip)."""
    try:
        bundle_dir = (path or Path.cwd()).resolve()
        if bundle_dir.is_file():
            bundle_dir = bundle_dir.parent
        from .packager import build_bundle

        result = build_bundle(bundle_dir, output_dir=output)
    except BundlerError as exc:
        _fail(str(exc))
        return

    console.print(
        f"[green]✓[/green] Built {_escape_markup(result.artifact_path.name)} "
        f"({result.file_count} files) → "
        f"{_escape_markup(str(result.artifact_path))}"
    )


===== ARQUIVO: src/specify_cli/bundles/command_info.py =====
"""Implementation of ``specify bundle info``."""

from __future__ import annotations

import json as _json
from pathlib import Path

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from .._file_policy import ProjectPolicyError
from . import BundlerError
from ._commands import (
    _build_stack,
    _bundle_overlaps,
    _expand_manifest,
    _fail,
    _trust_badge,
    _trust_level,
    bundle_app,
)
from .conflict import effective_setting
from .project import find_project_root
from .sources import _download_manifest
from .versioning import same_version, strip_version_prefix


@bundle_app.command("info")
def bundle_info(
    bundle_id: str = typer.Argument(..., help="Bundle id to inspect"),
    offline: bool = typer.Option(False, "--offline", help="Do not access the network"),
    as_json: bool = typer.Option(False, "--json", help="Emit JSON to stdout"),
    versions: bool = typer.Option(False, "--versions", help="List catalog versions"),
) -> None:
    """Show full metadata and the fully expanded component set (== what install adds)."""
    try:
        project_root = find_project_root() or Path.cwd()
        stack = _build_stack(project_root, offline=offline)
        resolved = stack.resolve(bundle_id)
        if versions is True:
            from .catalog_versions import available_versions

            available = available_versions(resolved.entry)
            if as_json:
                print(
                    _json.dumps(
                        {
                            "id": resolved.entry.id,
                            "versions": available,
                            "current": resolved.entry.version,
                            "source": resolved.source.id,
                            "install_policy": resolved.source.install_policy.value,
                        },
                        indent=2,
                    )
                )
                return
            console.print(
                f"Catalog versions for {_escape_markup(str(resolved.entry.id))}:"
            )
            for index, available_version in enumerate(available):
                current = " (current)" if index == 0 else ""
                console.print(f"  {_escape_markup(available_version)}{current}")
            console.print(
                f"  Source: {_escape_markup(str(resolved.source.id))} "
                f"({resolved.source.install_policy.value})"
            )
            if not resolved.install_allowed:
                console.print(
                    "[yellow]Discovery only; catalog installation is disabled.[/yellow]"
                )
            return
        # `info` must show the fully expanded component set that `install` would
        # apply (contracts/cli-commands.md). Expansion happens regardless of
        # install policy — discovery-only bundles stay inspectable; only
        # `install` is refused. But if the manifest itself can't be resolved
        # (e.g. --offline against an https:// download_url, or a download
        # failure), fail loudly and exit non-zero rather than silently
        # degrading to catalog `provides` counts, so users never mistake an
        # unverifiable bundle for a known/installable one.
        manifest = _download_manifest(resolved, offline=offline)
        expanded = _expand_manifest(
            project_root,
            manifest,
            offline=offline,
            stack=stack,
            download=_download_manifest,
        )
    except BundlerError as exc:
        _fail(str(exc), as_json=as_json and isinstance(exc.__cause__, ProjectPolicyError))
        return

    if expanded.has_references:
        overlaps = _bundle_overlaps(
            project_root,
            manifest,
            offline=offline,
            components=expanded.components,
        )
    else:
        # Preserve the flat command's established call shape and rendering.
        overlaps = _bundle_overlaps(project_root, manifest, offline=offline)
    components = _manifest_component_view(expanded)

    entry = resolved.entry
    if as_json:
        payload = {
            "id": entry.id,
            "name": entry.name,
            "version": entry.version,
            "role": entry.role,
            "description": entry.description,
            "author": entry.author,
            "license": entry.license,
            "source": resolved.source.id,
            "install_policy": resolved.source.install_policy.value,
            "provides": entry.provides,
            "requires": {"speckit_version": entry.requires_speckit_version},
            "verified": entry.verified,
            "trust": _trust_level(entry.verified),
            "integration": (
                manifest.integration.id if manifest and manifest.integration else None
            ),
            "components": components,
            "overlaps": overlaps,
        }
        if expanded.has_references:
            payload["references"] = _reference_view(expanded)
        print(_json.dumps(payload, indent=2))
        return

    console.print(
        f"\n[bold cyan]{_escape_markup(str(entry.id))}[/bold cyan] "
        f"v{_escape_markup(str(entry.version))} — "
        f"{_escape_markup(str(entry.name))}"
    )
    console.print(f"  Role: {_escape_markup(str(entry.role))}")
    console.print(f"  {_escape_markup(str(entry.description))}")
    console.print(
        f"  Author: {_escape_markup(str(entry.author))}   "
        f"License: {_escape_markup(str(entry.license))}"
    )
    console.print(
        f"  Source: {_escape_markup(str(resolved.source.id))} "
        f"({resolved.source.install_policy.value})"
    )
    console.print(f"  Trust: {_trust_badge(entry.verified)}")
    if entry.requires_speckit_version:
        console.print(
            f"  Requires Spec Kit: "
            f"{_escape_markup(str(entry.requires_speckit_version))}"
        )
    if manifest and manifest.integration:
        console.print(f"  Integration: {_escape_markup(str(manifest.integration.id))}")

    if expanded.has_references:
        console.print("\n  [bold]References:[/bold]")
        for reference in expanded.references:
            console.print(f"    - {_escape_markup(_format_reference(reference))}")

    if components:
        console.print("\n  [bold]Components[/bold] (added on install):")
        for kind in ("extensions", "presets", "steps", "workflows"):
            items = [c for c in components if c["kind"] == kind]
            if not items:
                continue
            console.print(f"    [bold]{kind}:[/bold]")
            for item in items:
                console.print(f"      - {_escape_markup(_format_component(item))}")
    else:
        console.print("\n  [bold]Provides:[/bold]")
        for kind in ("extensions", "presets", "steps", "workflows"):
            count = entry.provides.get(kind, 0)
            if count:
                console.print(f"    {kind}: {_escape_markup(str(count))}")

    if overlaps:
        console.print("\n  [yellow]Overlaps with already-installed bundles:[/yellow]")
        for overlap in overlaps:
            console.print(f"    [yellow]-[/yellow] {_escape_markup(str(overlap))}")

    if not resolved.install_allowed:
        console.print(
            "\n  [yellow]This source is discovery-only; the bundle cannot be "
            "installed from here.[/yellow]"
        )


def _manifest_component_view(expanded) -> list[dict]:
    """Flatten an expanded manifest to JSON-friendly component dictionaries."""
    if expanded is None:
        return []
    view: list[dict] = []
    for component in expanded.components:
        item = {
            "kind": component.kind,
            "id": component.id,
            "version": component.version,
        }
        if expanded.has_references and component.source is not None:
            item["source"] = component.source
        if component.priority is not None:
            item["priority"] = component.priority
        if component.strategy is not None:
            item["strategy"] = component.strategy
        if expanded.has_references:
            origin = expanded.origins.get((component.kind, component.id))
            if origin is not None and origin.origin:
                item["origin"] = list(origin.origin)
            if origin is not None and origin.overrides:
                item["overrides"] = [
                    _component_provenance(override.component, override.origin)
                    for override in origin.overrides
                ]
        view.append(item)
    return view


def _component_provenance(component, origin: tuple[str, ...]) -> dict:
    item = {
        "version": component.version,
        "origin": list(origin),
    }
    if component.source is not None:
        item["source"] = component.source
    if component.priority is not None:
        item["priority"] = component.priority
    if component.strategy is not None:
        item["strategy"] = component.strategy
    return item


def _reference_view(expanded) -> list[dict]:
    return [
        {
            "id": reference.id,
            "version": reference.version,
            "source": reference.source_id,
            "install_policy": (
                "install-allowed" if reference.install_allowed else "discovery-only"
            ),
            "via": list(reference.via),
            "verified": reference.verified,
            "trust": _trust_level(reference.verified),
        }
        for reference in expanded.references
    ]


def _format_reference(reference) -> str:
    # The label supplies its own "v", and an accepted pin may already carry one
    # (``v1.0.1``); strip it here so the text shows one prefix. The JSON view
    # keeps the recorded spelling.
    label = f"{reference.id} v{strip_version_prefix(reference.version)}"
    label += f" ({reference.source_id}"
    label += f"; {_trust_level(reference.verified)}"
    if reference.via:
        label += f"; via {' → '.join(reference.via)}"
    if not reference.install_allowed:
        label += "; discovery-only, not installable"
    label += ")"
    return label


def _format_component(item: dict) -> str:
    label = f"{item['id']} v{item['version']}" if item.get("version") else item["id"]
    extras = []
    if item.get("priority") is not None:
        extras.append(f"priority={item['priority']}")
    if item.get("strategy") is not None:
        extras.append(f"strategy={item['strategy']}")
    origin = item.get("origin")
    if origin:
        extras.append(f"from {' → '.join(origin)}")
    for override in item.get("overrides", []):
        extras.append(_format_override(item, override))
    if extras:
        label += f" ({', '.join(extras)})"
    return label


def _format_override(item: dict, override: dict) -> str:
    """Describe the settings replaced by an overriding component."""
    changed: list[str] = []
    old_version = override.get("version")
    current_version = item.get("version")
    versions_differ = (old_version is None) != (current_version is None)
    if (
        versions_differ
        or (
            old_version is not None
            and current_version is not None
            and not same_version(current_version, old_version)
        )
    ):
        changed.append(str(old_version) if old_version else "unpinned")

    kind = item.get("kind")
    for field in ("source", "priority", "strategy"):
        if kind is None:
            # Provenance without a kind compares raw values.
            differs = override.get(field) != item.get(field)
        else:
            differs = effective_setting(
                kind, field, override.get(field)
            ) != effective_setting(kind, field, item.get(field))
        if differs:
            value = override.get(field)
            changed.append(f"{field}={value if value is not None else '<unset>'}")

    origin = " → ".join(override.get("origin", []))
    if not changed:
        # Equivalent copies stay in the history; don't invent a difference.
        return f"also declared by {origin} (same as final)"
    return f"overrides {', '.join(changed)} from {origin}"


===== ARQUIVO: src/specify_cli/bundles/command_init.py =====
"""Implementation of ``specify bundle init``."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from . import BundlerError
from ._commands import (
    _default_script_type,
    _fail,
    _resolve_init_integration,
    _run_init,
    bundle_app,
)
from .command_install import bundle_install
from .project import require_project_root


@bundle_app.command("init")
def bundle_init(
    bundle: str = typer.Argument(None, help="Optional bundle to install after init"),
    integration: str = typer.Option(None, "--integration", help="Integration override"),
    offline: bool = typer.Option(False, "--offline", help="Do not access the network"),
) -> None:
    """Ensure the project is initialized (idempotent), then optionally install a bundle."""
    from .project import find_project_root

    try:
        project_root = find_project_root()
        if project_root is None:
            if bundle:
                # Install resolves and validates the manifest before initializing,
                # including the bundle-declared integration.
                bundle_install(
                    bundle, integration=integration, offline=offline, refresh=False
                )
                return
            init_integration = _resolve_init_integration(integration, None)
            console.print(
                f"[cyan]Initializing a Spec Kit project with integration "
                f"'{_escape_markup(str(init_integration))}'…[/cyan]"
            )
            _run_init(
                init_integration, script_type=_default_script_type(), offline=offline
            )
            project_root = require_project_root()
    except BundlerError as exc:
        _fail(str(exc))
        return

    console.print(
        f"[green]✓[/green] Spec Kit project ready at "
        f"{_escape_markup(str(project_root))}."
    )
    if bundle:
        bundle_install(
            bundle,
            integration=integration,
            offline=offline,
            refresh=False,
        )


===== ARQUIVO: src/specify_cli/bundles/command_install.py =====
"""Implementation of ``specify bundle install``."""

from __future__ import annotations

from pathlib import Path

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from . import BundlerError
from .expansion import require_installable
from ._commands import (
    _build_stack,
    _bundle_overlaps,
    _expand_manifest,
    _default_script_type,
    _fail_with_notes,
    _render_install_warnings,
    _resolve_init_integration,
    _run_init,
    _speckit_version,
    bundle_app,
)
from .project import active_integration, require_project_root
from .sources import (
    _download_manifest,
    _local_manifest_source,
    _validate_manifest_structure,
)


@bundle_app.command("install")
def bundle_install(
    bundle_id: str = typer.Argument(
        ...,
        help="Bundle id (from the catalog stack) or a local path to a .zip "
        "artifact, bundle directory, or bundle.yml",
    ),
    integration: str = typer.Option(None, "--integration", help="Override integration"),
    offline: bool = typer.Option(False, "--offline", help="Do not access the network"),
    refresh: bool = typer.Option(
        False,
        "--refresh",
        help="Refresh owned components from this bundle source",
    ),
    version: str | None = typer.Option(
        None,
        "--version",
        help="Install an exact bundle release from the catalog",
    ),
) -> None:
    """Install a bundle's full component set through each primitive's machinery.

    ``bundle_id`` may be a catalog bundle id, or a local path to a built
    artifact (``.zip``), a bundle directory, or a ``bundle.yml`` file. Local
    sources install directly without consulting the catalog stack, unless
    the manifest declares ``provides.bundles``: a local parent's references
    resolve through the catalog stack and need network access. Use
    ``--refresh`` to update owned components from a newer local source.
    """
    try:
        # Direct callers such as ``bundle init`` receive Typer's OptionInfo
        # default rather than a parsed option.
        if not isinstance(version, str):
            version = None
        if version is not None:
            if not version.strip():
                raise BundlerError("--version must not be blank.")
            if Path(bundle_id).expanduser().exists():
                raise BundlerError(
                    "--version requires a catalog bundle ID, not a local path."
                )
            if refresh:
                raise BundlerError("--version cannot be used with --refresh.")
        from .project import find_project_root
        from .adapters import DefaultPrimitiveInstaller
        from .installer import install_bundle
        from .resolver import resolve_install_plan

        project_root = find_project_root()
        stack = None

        local_manifest = _local_manifest_source(bundle_id)
        if local_manifest is not None:
            manifest = local_manifest
            _validate_manifest_structure(
                manifest,
                source=f"Local bundle source {bundle_id!r}",
            )
        else:
            stack = _build_stack(project_root or Path.cwd(), offline=offline)
            resolved = stack.resolve(bundle_id, version)

            if not resolved.install_allowed:
                raise BundlerError(
                    f"Bundle '{bundle_id}' resolves only from a discovery-only source "
                    f"('{resolved.source.id}'); it cannot be installed from there."
                )
            manifest = _download_manifest(resolved, offline=offline)

        expanded = _expand_manifest(
            project_root or Path.cwd(),
            manifest,
            offline=offline,
            stack=stack,
            download=_download_manifest,
        )
        require_installable(expanded)

        if project_root is None:
            init_integration = _resolve_init_integration(integration, manifest)
            # Resolve all hard compatibility gates before ``specify init``.
            # Otherwise an incompatible but structurally valid bundle would
            # initialize a project and only then fail its version/integration
            # checks, leaving state behind after a failed install.
            resolve_install_plan(
                expanded,
                speckit_version=_speckit_version(),
                active_integration=init_integration,
                integration_explicit=True,
            )
            console.print(
                f"[cyan]No Spec Kit project here; initializing with integration "
                f"'{_escape_markup(str(init_integration))}'…[/cyan]"
            )
            _run_init(
                init_integration, script_type=_default_script_type(), offline=offline
            )
            project_root = require_project_root()

        for overlap in _bundle_overlaps(
            project_root,
            manifest,
            offline=offline,
            components=expanded.components,
        ):
            console.print(f"[yellow]![/yellow] {_escape_markup(str(overlap))}")

        # For an already-initialized project, the project's recorded active
        # integration is authoritative — an explicit --integration must not be
        # able to bypass the FR-019 integration-clash guard. The override only
        # selects the integration at init time (handled above) or confirms the
        # target when the active integration cannot be determined.
        detected = active_integration(project_root)
        plan = resolve_install_plan(
            expanded,
            speckit_version=_speckit_version(),
            active_integration=detected if detected is not None else integration,
            integration_explicit=bool(integration) and detected is None,
        )
        for warning in plan.warnings:
            console.print(f"[yellow]![/yellow] {_escape_markup(str(warning))}")

        result = install_bundle(
            project_root,
            plan,
            DefaultPrimitiveInstaller(allow_network=not offline),
            manifest=manifest,
            refresh=refresh,
        )
    except BundlerError as exc:
        _fail_with_notes(exc)
        return

    _render_install_warnings(result)
    refresh_summary = (
        f", {len(result.refreshed)} refreshed, {len(result.uninstalled)} removed"
        if refresh
        else ""
    )
    console.print(
        f"[green]✓[/green] Installed '{_escape_markup(str(result.bundle_id))}' "
        f"({len(result.installed)} added, {len(result.skipped)} already present"
        f"{refresh_summary})."
    )


===== ARQUIVO: src/specify_cli/bundles/command_list.py =====
"""Implementation of ``specify bundle list``."""

from __future__ import annotations

import json as _json

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from .._file_policy import ProjectPolicyError
from . import BundlerError
from ._commands import _fail, bundle_app
from .project import require_project_root
from .records import load_records


@bundle_app.command("list")
def bundle_list(
    as_json: bool = typer.Option(False, "--json", help="Emit JSON to stdout"),
) -> None:
    """List bundles currently installed in the project with versions."""
    try:
        project_root = require_project_root()
        records = load_records(project_root)
    except BundlerError as exc:
        _fail(str(exc), as_json=as_json and isinstance(exc.__cause__, ProjectPolicyError))
        return

    if as_json:
        print(_json.dumps([r.to_dict() for r in records], indent=2))
        return

    if not records:
        console.print("[yellow]No bundles installed.[/yellow]")
        console.print("\nInstall one with: [cyan]specify bundle install <id>[/cyan]")
        return

    console.print("\n[bold cyan]Installed bundles:[/bold cyan]\n")
    for record in records:
        console.print(
            f"  [bold]{_escape_markup(str(record.bundle_id))}[/bold] "
            f"v{_escape_markup(str(record.version))} "
            f"[dim]({len(record.required_components)} components, "
            f"installed {_escape_markup(str(record.installed_at))})[/dim]"
        )


===== ARQUIVO: src/specify_cli/bundles/command_remove.py =====
"""Implementation of ``specify bundle remove``."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from . import BundlerError
from ._commands import _fail, bundle_app
from .project import require_project_root


@bundle_app.command("remove")
def bundle_remove(
    bundle_id: str = typer.Argument(..., help="Installed bundle id to remove"),
) -> None:
    """Uninstall only the components this bundle contributed (no collateral removals)."""
    try:
        project_root = require_project_root()
        from .adapters import DefaultPrimitiveInstaller
        from .installer import remove_bundle

        result = remove_bundle(project_root, bundle_id, DefaultPrimitiveInstaller())
    except BundlerError as exc:
        _fail(str(exc))
        return

    console.print(
        f"[green]✓[/green] Removed '{_escape_markup(str(result.bundle_id))}' "
        f"({len(result.uninstalled)} uninstalled, {len(result.skipped)} kept for other bundles)."
    )


===== ARQUIVO: src/specify_cli/bundles/command_search.py =====
"""Implementation of ``specify bundle search``."""

from __future__ import annotations

import json as _json
from pathlib import Path

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from .._file_policy import ProjectPolicyError
from . import BundlerError
from ._commands import bundle_app, _build_stack, _fail, _trust_badge, _trust_level
from .project import find_project_root


@bundle_app.command("search")
def bundle_search(
    query: str = typer.Argument("", help="Optional text query"),
    offline: bool = typer.Option(False, "--offline", help="Do not access the network"),
    as_json: bool = typer.Option(False, "--json", help="Emit JSON to stdout"),
) -> None:
    """List matching bundles across the active catalog stack."""
    try:
        project_root = find_project_root() or Path.cwd()
        stack = _build_stack(project_root, offline=offline)
        results = stack.search(query)
    except BundlerError as exc:
        _fail(str(exc), as_json=as_json and isinstance(exc.__cause__, ProjectPolicyError))
        return

    if as_json:
        payload = [
            {
                "id": r.entry.id,
                "name": r.entry.name,
                "role": r.entry.role,
                "version": r.entry.version,
                "description": r.entry.description,
                "source": r.source.id,
                "install_policy": r.source.install_policy.value,
                "verified": r.entry.verified,
                "trust": _trust_level(r.entry.verified),
            }
            for r in results
        ]
        print(_json.dumps(payload, indent=2))
        return

    if not results:
        console.print("[yellow]No matching bundles found.[/yellow]")
        return

    console.print("\n[bold cyan]Bundles:[/bold cyan]\n")
    for r in results:
        policy = "[dim](discovery-only)[/dim]" if not r.source.install_allowed else ""
        console.print(
            f"  [bold]{_escape_markup(str(r.entry.id))}[/bold] "
            f"v{_escape_markup(str(r.entry.version))} — "
            f"{_escape_markup(str(r.entry.name))} "
            f"[dim]({_escape_markup(str(r.entry.role))})[/dim] "
            f"{_trust_badge(r.entry.verified)} {policy}"
        )
        console.print(f"    {_escape_markup(str(r.entry.description))}")
        console.print(f"    [dim]source: {_escape_markup(str(r.source.id))}[/dim]")


===== ARQUIVO: src/specify_cli/bundles/command_update.py =====
"""Implementation of ``specify bundle update``."""

from __future__ import annotations

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from . import BundlerError
from .expansion import require_installable
from ._commands import (
    _build_stack,
    _expand_manifest,
    _fail_with_notes,
    _render_install_warnings,
    _speckit_version,
    bundle_app,
)
from .project import active_integration, require_project_root
from .records import load_records
from .sources import _download_manifest


@bundle_app.command("update")
def bundle_update(
    bundle_id: str = typer.Argument(None, help="Bundle id, or omit with --all"),
    all_bundles: bool = typer.Option(
        False, "--all", help="Update every installed bundle"
    ),
    integration: str = typer.Option(None, "--integration", help="Override integration"),
    offline: bool = typer.Option(False, "--offline", help="Do not access the network"),
) -> None:
    """Re-resolve and refresh a bundle's components via each primitive's update path."""
    try:
        project_root = require_project_root()
        records = load_records(project_root)
        if not all_bundles and not bundle_id:
            raise BundlerError("Specify a bundle id or use --all.")
        targets = [r.bundle_id for r in records] if all_bundles else [bundle_id]
        if not targets:
            console.print("[yellow]No installed bundles to update.[/yellow]")
            return

        stack = _build_stack(project_root, offline=offline)
        from .adapters import DefaultPrimitiveInstaller
        from .installer import install_bundle
        from .resolver import resolve_install_plan

        installer = DefaultPrimitiveInstaller(allow_network=not offline)
        for target in targets:
            if not any(r.bundle_id == target for r in records):
                raise BundlerError(f"Bundle '{target}' is not installed.")
            resolved = stack.resolve(target)
            if not resolved.install_allowed:
                raise BundlerError(
                    f"Bundle '{target}' resolves only from a discovery-only source "
                    f"('{resolved.source.id}'); it cannot be updated from there. "
                    "Update requires an install-allowed source (FR-025)."
                )
            manifest = _download_manifest(resolved, offline=offline)
            expanded = _expand_manifest(
                project_root,
                manifest,
                offline=offline,
                stack=stack,
                download=_download_manifest,
            )
            require_installable(expanded)
            detected = active_integration(project_root)
            plan = resolve_install_plan(
                expanded,
                speckit_version=_speckit_version(),
                active_integration=detected if detected is not None else integration,
                integration_explicit=bool(integration) and detected is None,
            )
            if expanded.has_references:
                for warning in plan.warnings:
                    console.print(f"[yellow]![/yellow] {_escape_markup(str(warning))}")
            result = install_bundle(
                project_root, plan, installer, manifest=manifest, refresh=True
            )
            _render_install_warnings(result)
            console.print(
                f"[green]✓[/green] Updated '{_escape_markup(str(target))}' "
                f"to v{_escape_markup(str(plan.version))}."
            )
    except BundlerError as exc:
        _fail_with_notes(exc)
        return


===== ARQUIVO: src/specify_cli/bundles/command_validate.py =====
"""Implementation of ``specify bundle validate``."""

from __future__ import annotations

from pathlib import Path

import typer
from rich.markup import escape as _escape_markup

from .._console import console
from . import BundlerError
from ._commands import _expand_manifest, _fail, bundle_app
from .expansion import discovery_only_messages
# Kept at module scope as the command's download monkeypatch point for tests.
from .sources import _download_manifest
from .validator import ValidationReport


@bundle_app.command("validate")
def bundle_validate(
    path: Path = typer.Option(
        None, "--path", help="Bundle directory or bundle.yml (default: cwd)"
    ),
    offline: bool = typer.Option(
        False,
        "--offline",
        help="Do not access catalogs; verify references against bundled/installed only",
    ),
) -> None:
    """Report whether the manifest is well-formed and references resolve."""
    try:
        manifest_path = _resolve_manifest_path(path)
        from .manifest import BundleManifest

        manifest = BundleManifest.from_file(manifest_path)
        report = _validate(manifest, manifest_path, offline=offline)
    except BundlerError as exc:
        _fail(str(exc))
        return

    for warning in report.warnings:
        console.print(f"[yellow]![/yellow] {_escape_markup(str(warning))}")
    if not report.ok:
        console.print("[red]Manifest is invalid:[/red]")
        for error in report.errors:
            console.print(f"  [red]-[/red] {_escape_markup(str(error))}")
        raise typer.Exit(code=1)
    console.print(
        f"[green]✓[/green] {_escape_markup(str(manifest.bundle.id))} "
        "is well-formed and valid."
    )


def _validate(manifest, manifest_path: Path, *, offline: bool) -> ValidationReport:
    """Run structural, expansion, and component checks in stable phases."""
    from .project import find_project_root
    from .references import make_reference_checker
    from .validator import validate_manifest

    ref_root = find_project_root(manifest_path.parent) or Path.cwd()
    ref_warnings: list[str] = []
    checker = make_reference_checker(
        ref_root, allow_network=not offline, warnings=ref_warnings
    )

    # A flat manifest retains the historical single validation call and output.
    if not manifest.bundles:
        report = validate_manifest(manifest, reference_checker=checker)
        report.warnings.extend(ref_warnings)
        return report

    # Structural errors on a reference-bearing manifest must not resolve or
    # download anything. The structural phase intentionally performs no
    # reference checks.
    structural = validate_manifest(manifest)
    if structural.errors:
        return structural

    if offline:
        report = validate_manifest(manifest, reference_checker=checker)
        report.warnings.extend(ref_warnings)
        report.warnings.extend(_offline_reference_warnings(manifest))
        return report

    try:
        expanded = _expand_manifest(
            ref_root,
            manifest,
            offline=False,
            download=_download_manifest,
        )
    except BundlerError as exc:
        # Structural checks already passed, so ``checked`` holds only the
        # reference checker's own-component errors; the expansion error leads.
        checked = validate_manifest(manifest, reference_checker=checker)
        checked.errors.insert(0, str(exc))
        checked.warnings.extend(ref_warnings)
        return checked

    report = validate_manifest(
        manifest,
        reference_checker=checker,
        components=expanded.components,
        origins={key: origin.origin for key, origin in expanded.origins.items()},
    )
    report.errors.extend(discovery_only_messages(expanded))
    report.warnings.extend(ref_warnings)
    report.warnings.extend(expanded.warnings)
    return report


def _offline_reference_warnings(manifest) -> list[str]:
    return [
        f"Offline: bundle reference '{reference.id}@{reference.version}' "
        f"({manifest.bundle.id} → {reference.id}) was not expanded."
        for reference in manifest.bundles
    ]


def _resolve_manifest_path(path: Path | None) -> Path:
    target = (path or Path.cwd()).resolve()
    if target.is_dir():
        target = target / "bundle.yml"
    if not target.exists():
        raise BundlerError(f"No bundle.yml found at '{target}'.")
    return target


===== ARQUIVO: src/specify_cli/bundles/component_catalog.py =====
"""Resolve bundle components from the first trustworthy catalog source."""

from __future__ import annotations

import ssl
from http.client import HTTPException
from urllib.error import HTTPError, URLError

from ..authentication.github import GitHubCliAuthError
from ..authentication.http import URLPolicyError
from . import BundlerError
from .manifest import ComponentRef


class CatalogUnavailable(BundlerError):
    """The winning component source cannot be determined right now."""


def _is_unavailable(exc: BaseException) -> bool:
    seen: set[int] = set()
    while exc is not None and id(exc) not in seen:
        seen.add(id(exc))
        if isinstance(exc, (GitHubCliAuthError, URLPolicyError)):
            return False
        if isinstance(exc, HTTPError):
            return exc.code in (408, 429) or 500 <= exc.code <= 599
        if isinstance(exc, URLError):
            return not isinstance(exc.reason, (ssl.SSLError, ValueError))
        if isinstance(exc, (ConnectionError, TimeoutError, HTTPException)):
            return True
        exc = exc.__cause__ or exc.__context__
    return False


def _source_entries(data: object, component: ComponentRef, url: str) -> dict | list:
    entries = data.get(component.kind) if isinstance(data, dict) else None
    if not isinstance(entries, (dict, list)):
        raise BundlerError(
            f"Invalid {component.kind[:-1]} catalog from {url}: "
            f"missing or malformed {component.kind} metadata."
        )
    return entries


def _matching_entry(entries: dict | list, component: ComponentRef, url: str) -> dict | None:
    if isinstance(entries, dict):
        if component.id not in entries:
            return None
        found = entries[component.id]
        if not isinstance(found, dict):
            raise BundlerError(
                f"Invalid {component.kind[:-1]} catalog entry for '{component.id}' "
                f"from {url}: expected an object."
            )
        if "id" in found and found["id"] != component.id:
            raise BundlerError(
                f"Invalid {component.kind[:-1]} catalog entry for '{component.id}' "
                f"from {url}: declared ID {found['id']!r} does not match the catalog key."
            )
        return {**found, "id": component.id}

    seen: set[str] = set()
    found = None
    for item in entries:
        if not isinstance(item, dict):
            raise BundlerError(
                f"Invalid {component.kind[:-1]} catalog entry from {url}: "
                "expected an object."
            )
        item_id = item.get("id")
        if not isinstance(item_id, str):
            raise BundlerError(
                f"Invalid {component.kind[:-1]} ID in catalog {url}: expected a string."
            )
        item_id = item_id.strip() if component.kind == "steps" else item_id
        if not item_id:
            raise BundlerError(
                f"Invalid {component.kind[:-1]} ID in catalog {url}: empty ID."
            )
        if item_id in seen:
            raise BundlerError(
                f"Duplicate {component.kind[:-1]} ID '{item_id}' in catalog {url}."
            )
        seen.add(item_id)
        if item_id == component.id:
            found = {**item, "id": item_id}
    return found


def winning_catalog_entry(catalog, component: ComponentRef) -> dict | None:
    """Read sources in priority order rather than accepting a lower match on error.

    The component catalogs' public ID lookup skips failed catalogs. Bundles
    cannot do that: an unreadable higher source may own the requested ID.
    Reuse each catalog's authenticated, cached, redirect-checked fetcher and
    its existing release selector; only the strict winner policy lives here.
    """
    from ..extensions import ExtensionError
    from ..presets import PresetError
    from ..workflows.catalog import StepCatalogError, WorkflowCatalogError

    sources = catalog.get_active_catalogs()
    if component.source and sum(
        source.name == component.source for source in sources
    ) > 1:
        raise BundlerError(
            f"{component.kind[:-1]} '{component.id}' requests ambiguous catalog "
            f"source '{component.source}': multiple active catalogs share this name. "
            "Give each catalog a unique name before installing."
        )

    for source in sources:
        try:
            data = catalog._fetch_single_catalog(source)
        except (
            ExtensionError, PresetError, WorkflowCatalogError, StepCatalogError,
            OSError, HTTPException, UnicodeError, ValueError, TypeError,
            RecursionError,
        ) as exc:
            if _is_unavailable(exc):
                raise CatalogUnavailable(
                    f"Catalog '{source.name}' is unreachable: {exc}"
                ) from exc
            raise BundlerError(
                f"Invalid {component.kind[:-1]} catalog from {source.url}: {exc}"
            ) from exc

        entries = _source_entries(data, component, source.url)
        found = _matching_entry(entries, component, source.url)
        if found is not None:
            return {
                **found,
                "_catalog_name": source.name,
                "_install_allowed": source.install_allowed,
            }
    return None


def select_catalog_release(component: ComponentRef, entry: dict) -> dict | None:
    """Select from the already-fetched winning entry without a second lookup."""
    if component.kind == "extensions":
        from ..extensions._catalog_versions import select_release

        return select_release(entry, component.version)
    if component.kind == "presets":
        from ..presets._catalog_versions import select_release

        return select_release(entry, component.version)
    if component.kind == "workflows":
        from ..workflows.catalog._versions import select_release

        return select_release(entry, component.version)
    from ..workflows.step.catalog._versions import select_release

    return select_release(entry, component.id, component.version)


===== ARQUIVO: src/specify_cli/bundles/conflict.py =====
"""Conflict detection across the installed-bundle stack."""
from __future__ import annotations

from dataclasses import dataclass, field

from .manifest import BundleManifest, ComponentRef
from .primitives import DEFAULT_PRIORITY
from .records import InstalledBundleRecord
from .versioning import same_version


@dataclass
class ConflictReport:
    integration_clash: str | None = None  # message when a hard clash exists
    version_clashes: list[str] = field(default_factory=list)
    overlaps: list[str] = field(default_factory=list)  # components already required

    @property
    def has_blocking_conflict(self) -> bool:
        return self.integration_clash is not None or bool(self.version_clashes)


def effective_setting(
    kind: str, field: str, value, *, extension_priority: bool = True
):
    """Return *value* as it affects install for a component of *kind*.

    ``priority`` applies to presets and, when *extension_priority* is true,
    extensions, where an omitted value installs as ``DEFAULT_PRIORITY``.
    ``strategy`` applies to presets only. Settings that do not apply return
    ``None``; ``source`` always applies.
    """
    if field == "priority":
        if kind == "extensions" and extension_priority:
            return DEFAULT_PRIORITY if value is None else value
        return value if kind == "presets" else None
    if field == "strategy":
        return value if kind == "presets" else None
    return value


def component_setting_differences(
    a: ComponentRef, b: ComponentRef, *, extension_priority: bool = True
) -> list[str]:
    """Return install-affecting setting fields that differ between two refs.

    Compares ``source``, ``priority`` and ``strategy`` through
    :func:`effective_setting`. Versions are intentionally not compared.
    """
    return [
        field
        for field in ("source", "priority", "strategy")
        if effective_setting(
            a.kind, field, getattr(a, field), extension_priority=extension_priority
        )
        != effective_setting(
            b.kind, field, getattr(b, field), extension_priority=extension_priority
        )
    ]


def component_differences(
    a: ComponentRef, b: ComponentRef, *, extension_priority: bool = True
) -> list[str]:
    """Install-affecting differences between two refs of the same kind:id.

    Version is compared through ``same_version`` (``v1.0.0`` == ``1.0.0``);
    ``source``, ``priority`` and ``strategy`` through ``effective_setting``.
    An empty list means the two refs install identically.
    """
    different: list[str] = []
    if a.version is None or b.version is None:
        if a.version != b.version:
            different.append("version")
    elif not same_version(a.version, b.version):
        different.append("version")
    different.extend(
        component_setting_differences(a, b, extension_priority=extension_priority)
    )
    return different


def same_requirement(
    a: ComponentRef, b: ComponentRef, *, extension_priority: bool = True
) -> bool:
    """True when *a* and *b* describe the same installable requirement."""
    return (
        a.kind == b.kind
        and a.id == b.id
        and not component_differences(a, b, extension_priority=extension_priority)
    )


def detect_conflicts(
    manifest: BundleManifest,
    active_integration: str | None,
    installed: list[InstalledBundleRecord],
    components: list[ComponentRef] | None = None,
) -> ConflictReport:
    report = ConflictReport()

    if (
        manifest.integration is not None
        and active_integration
        and manifest.integration.id != active_integration
    ):
        report.integration_clash = (
            f"Bundle targets integration '{manifest.integration.id}' but the "
            f"project's active integration is '{active_integration}'."
        )

    already: dict[tuple[str, str], list[tuple[str, str | None]]] = {}
    for record in installed:
        for component in record.required_components:
            already.setdefault((component.kind, component.id), []).append(
                (record.bundle_id, component.version)
            )

    selected_components = manifest.components if components is None else components
    for component in selected_components:
        for owner, version in already.get((component.kind, component.id), []):
            if owner == manifest.bundle.id:
                continue
            if component.version and (
                not version or not same_version(component.version, version)
            ):
                report.version_clashes.append(
                    f"{component.kind[:-1]} '{component.id}' requires version "
                    f"{component.version}, but bundle '{owner}' already requires "
                    f"version {version or '<unknown>'}. Only one version can be "
                    "installed per ID."
                )
            else:
                report.overlaps.append(
                    f"{component.kind[:-1]} '{component.id}' is already required by "
                    f"bundle '{owner}'."
                )

    return report


===== ARQUIVO: src/specify_cli/bundles/manifest.py =====
"""Bundle manifest model (``bundle.yml``) — parsing and structural normalization.

Mirrors ``contracts/bundle-manifest.schema.md``. Structural validation (shape,
required fields, enum/semver checks) lives here; *reference* resolution against a
catalog stack lives in the validator/resolver services.
"""
from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from . import BundlerError
from .versioning import is_semver
from .yamlio import load_yaml

SUPPORTED_SCHEMA_VERSIONS = {"1.0", "1.1"}
PRESET_STRATEGIES = {"replace", "prepend", "append", "wrap"}

COMPONENT_KINDS = ("extensions", "presets", "steps", "workflows")

# A bundle id must be a filesystem-safe slug: it is interpolated into artifact
# filenames (e.g. ``<id>-<version>.zip``), so path separators or traversal
# segments must never appear.
_SAFE_BUNDLE_ID = re.compile(r"^[a-z0-9](?:[a-z0-9._-]*[a-z0-9])?$")


@dataclass(frozen=True)
class ComponentRef:
    """A pointer to an existing Spec Kit primitive a bundle installs."""

    kind: str  # one of COMPONENT_KINDS (singularized concept), stored plural-of-origin
    id: str
    version: str | None = None
    source: str | None = None
    priority: int | None = None  # extensions and presets only
    strategy: str | None = None  # presets only

    def label(self) -> str:
        return f"{self.kind[:-1]}:{self.id}@{self.version or 'unpinned'}"


@dataclass(frozen=True)
class BundleRef:
    """A pointer to another bundle, pinned to an exact version."""

    id: str
    version: str | None = None
    source: str | None = None  # expected winning bundle catalog ID

    def label(self) -> str:
        return f"bundle:{self.id}@{self.version or 'unpinned'}"


@dataclass(frozen=True)
class IntegrationRef:
    id: str


@dataclass(frozen=True)
class Requires:
    speckit_version: str
    tools: tuple[str, ...] = ()
    mcp: tuple[str, ...] = ()


@dataclass(frozen=True)
class BundleMeta:
    id: str
    name: str
    version: str
    role: str
    description: str
    author: str
    license: str


@dataclass
class BundleManifest:
    schema_version: str
    bundle: BundleMeta
    requires: Requires
    integration: IntegrationRef | None = None
    extensions: list[ComponentRef] = field(default_factory=list)
    presets: list[ComponentRef] = field(default_factory=list)
    steps: list[ComponentRef] = field(default_factory=list)
    workflows: list[ComponentRef] = field(default_factory=list)
    bundles: list[BundleRef] = field(default_factory=list)
    tags: tuple[str, ...] = ()
    source_path: Path | None = None

    @property
    def components(self) -> list[ComponentRef]:
        """Own installable component references in deterministic order.

        Excludes ``bundles``: referenced bundles are expanded separately.
        """
        return [*self.extensions, *self.presets, *self.steps, *self.workflows]

    # -- construction ---------------------------------------------------------

    @classmethod
    def from_file(cls, path: Path) -> BundleManifest:
        data = load_yaml(path)
        manifest = cls.from_dict(data)
        manifest.source_path = Path(path)
        return manifest

    @classmethod
    def from_dict(cls, data: Any) -> BundleManifest:
        if not isinstance(data, dict):
            raise BundlerError("Manifest must be a YAML mapping at the top level.")

        schema_version = _text(data.get("schema_version"))

        bundle_raw = data.get("bundle")
        if not isinstance(bundle_raw, dict):
            raise BundlerError("Manifest is missing the required 'bundle' mapping.")
        meta = BundleMeta(
            id=_text(bundle_raw.get("id")),
            name=_text(bundle_raw.get("name")),
            version=_text(bundle_raw.get("version")),
            role=_text(bundle_raw.get("role")),
            description=_text(bundle_raw.get("description")),
            author=_text(bundle_raw.get("author")),
            license=_text(bundle_raw.get("license")),
        )

        requires_raw = data.get("requires")
        if requires_raw is None:
            requires_raw = {}
        elif not isinstance(requires_raw, dict):
            raise BundlerError("'requires' must be a mapping when present.")
        requires = Requires(
            speckit_version=_text(requires_raw.get("speckit_version")),
            tools=_parse_str_list(requires_raw.get("tools"), "requires.tools"),
            mcp=_parse_str_list(requires_raw.get("mcp"), "requires.mcp"),
        )

        integration = None
        integration_raw = data.get("integration")
        # Mirror the requires/provides guards above: a present-but-non-mapping
        # 'integration' (e.g. a bare string "copilot") was silently dropped,
        # leaving the bundle wrongly integration-agnostic. Reject it instead.
        if integration_raw is not None and not isinstance(integration_raw, dict):
            raise BundlerError("'integration' must be a mapping when present.")
        if isinstance(integration_raw, dict):
            # A mapping without a usable id was silently mishandled: a
            # missing or empty id fell through to integration=None (the
            # declared integration was dropped and the bundle validated as
            # integration-agnostic), while a whitespace-only id passed the
            # old truthiness check and became IntegrationRef(id="").
            # Reject all three instead.
            integration_id = _text(integration_raw.get("id"))
            if not integration_id:
                raise BundlerError(
                    "'integration' mapping must include a non-empty 'id'."
                )
            integration = IntegrationRef(id=integration_id)

        provides = data.get("provides")
        if provides is None:
            provides = {}
        elif not isinstance(provides, dict):
            raise BundlerError("'provides' must be a mapping when present.")

        tags_raw = data.get("tags")
        if tags_raw is None:
            tags_raw = []
        else:
            tags_raw = _parse_str_list(tags_raw, "tags")

        manifest = cls(
            schema_version=schema_version,
            bundle=meta,
            requires=requires,
            integration=integration,
            extensions=_parse_refs("extensions", provides.get("extensions")),
            presets=_parse_refs("presets", provides.get("presets")),
            steps=_parse_refs("steps", provides.get("steps")),
            workflows=_parse_refs("workflows", provides.get("workflows")),
            bundles=_parse_bundle_refs(provides.get("bundles")),
            tags=tuple(str(t) for t in tags_raw),
        )
        return manifest

    # -- structural validation ------------------------------------------------

    def structural_errors(self) -> list[str]:
        """Return a list of human-readable structural problems (empty == valid)."""
        errors: list[str] = []

        if self.schema_version not in SUPPORTED_SCHEMA_VERSIONS:
            errors.append(
                f"schema_version '{self.schema_version or '<missing>'}' is not supported "
                f"(supported: {sorted(SUPPORTED_SCHEMA_VERSIONS)})."
            )

        required = {
            "bundle.id": self.bundle.id,
            "bundle.name": self.bundle.name,
            "bundle.version": self.bundle.version,
            "bundle.role": self.bundle.role,
            "bundle.description": self.bundle.description,
            "bundle.author": self.bundle.author,
            "bundle.license": self.bundle.license,
            "requires.speckit_version": self.requires.speckit_version,
        }
        for field_path, value in required.items():
            if not value:
                errors.append(f"Missing required field: {field_path}.")

        if self.bundle.version and not is_semver(self.bundle.version):
            errors.append(f"bundle.version '{self.bundle.version}' is not valid semver.")

        if self.bundle.id and not _SAFE_BUNDLE_ID.match(self.bundle.id):
            errors.append(
                f"bundle.id '{self.bundle.id}' must be a slug "
                "(lowercase letters, digits, '.', '_', '-'; no path separators)."
            )

        seen_components: set[tuple[str, str]] = set()
        for ref in self.components:
            if not ref.id:
                errors.append(f"A {ref.kind[:-1]} entry is missing its 'id'.")
            elif (ref.kind, ref.id) in seen_components:
                errors.append(
                    f"Duplicate {ref.kind[:-1]} '{ref.id}' in provides; "
                    "declare each component ID only once per kind."
                )
            else:
                seen_components.add((ref.kind, ref.id))
            if ref.kind != "steps" and not ref.version:
                errors.append(
                    f"{ref.kind[:-1]} '{ref.id or '<unknown>'}' must be pinned to a 'version'."
                )
            if ref.version and not is_semver(ref.version):
                errors.append(
                    f"{ref.kind[:-1]} '{ref.id}' has invalid version '{ref.version}'."
                )
            # Preset and extension installs refuse a priority below 1, which
            # would otherwise surface only mid-install, after earlier components.
            if (
                ref.kind in ("extensions", "presets")
                and ref.priority is not None
                and ref.priority < 1
            ):
                errors.append(
                    f"{ref.kind[:-1]} '{ref.id}' priority must be 1 or higher, "
                    f"got {ref.priority}."
                )

        if self.bundles and self.schema_version != "1.1":
            errors.append('Bundle references require schema_version "1.1".')

        seen_bundles: set[str] = set()
        for bundle_ref in self.bundles:
            if not bundle_ref.id:
                errors.append("A bundle reference is missing its 'id'.")
            else:
                if not _SAFE_BUNDLE_ID.match(bundle_ref.id):
                    errors.append(
                        f"Bundle reference id '{bundle_ref.id}' must be a slug "
                        "(lowercase letters, digits, '.', '_', '-'; no path separators)."
                    )
                if bundle_ref.id in seen_bundles:
                    errors.append(
                        f"Duplicate bundle reference '{bundle_ref.id}' in provides; "
                        "declare each bundle reference only once."
                    )
                seen_bundles.add(bundle_ref.id)
                if bundle_ref.id == self.bundle.id:
                    errors.append(
                        f"Bundle reference '{bundle_ref.id}' is invalid: "
                        "a bundle cannot reference itself."
                    )
            if not bundle_ref.version:
                errors.append(
                    f"bundle reference '{bundle_ref.id or '<unknown>'}' "
                    "must be pinned to a 'version'."
                )
            elif not is_semver(bundle_ref.version):
                errors.append(
                    f"bundle reference '{bundle_ref.id}' has invalid version "
                    f"'{bundle_ref.version}'."
                )

        for ref in self.presets:
            if ref.priority is None:
                errors.append(f"preset '{ref.id}' must declare an integer 'priority'.")
            if ref.strategy is None or ref.strategy not in PRESET_STRATEGIES:
                errors.append(
                    f"preset '{ref.id}' has invalid strategy '{ref.strategy}' "
                    f"(must be one of {sorted(PRESET_STRATEGIES)})."
                )

        return errors

    def is_agnostic(self) -> bool:
        """True when the bundle declares no integration (inherits the active one)."""
        return self.integration is None


def _text(raw: Any) -> str:
    """Coerce a manifest scalar into stripped text, mapping an explicit null to ``""``.

    A ``.get(key, "")`` default only covers a *missing* key. A key that is
    present but null -- how YAML spells an empty field (``author:`` with nothing
    after it) -- yields ``None``, and ``str(None)`` is the literal ``"None"``.
    That text is non-empty, so it sailed past the ``if not value`` required-field
    checks in :meth:`BundleManifest.structural_errors`: an empty required field
    was silently accepted and the bundle shipped ``"None"`` as its
    author/license/description.
    """
    if raw is None:
        return ""
    return str(raw).strip()


def _parse_str_list(raw: Any, field_name: str) -> tuple[str, ...]:
    """Parse a manifest list-of-strings field into a tuple of strings.

    Rejects a bare string/bytes (which would otherwise be iterated
    character-by-character), any non-list/tuple, and any non-string member,
    matching the manifest contract (``string[]``).
    """
    if raw is None:
        return ()
    if isinstance(raw, (str, bytes)) or not isinstance(raw, (list, tuple)):
        raise BundlerError(f"'{field_name}' must be a list of strings when present.")
    if any(not isinstance(item, str) for item in raw):
        raise BundlerError(f"'{field_name}' must be a list of strings when present.")
    return tuple(raw)


def _parse_refs(kind: str, raw: Any) -> list[ComponentRef]:
    if raw is None:
        return []
    if not isinstance(raw, list):
        raise BundlerError(f"provides.{kind} must be a list when present.")
    refs: list[ComponentRef] = []
    for item in raw:
        if not isinstance(item, dict):
            raise BundlerError(f"Each provides.{kind} entry must be a mapping.")
        priority = _parse_priority(kind, item.get("priority"))
        refs.append(
            ComponentRef(
                kind=kind,
                id=_text(item.get("id")),
                version=(str(item["version"]).strip() if item.get("version") else None),
                source=(str(item["source"]).strip() if item.get("source") else None),
                priority=priority,
                strategy=(str(item["strategy"]).strip() if item.get("strategy") else None),
            )
        )
    return refs


def _parse_bundle_refs(raw: Any) -> list[BundleRef]:
    if raw is None:
        return []
    if not isinstance(raw, list):
        raise BundlerError("provides.bundles must be a list when present.")
    refs: list[BundleRef] = []
    for item in raw:
        if not isinstance(item, dict):
            raise BundlerError("Each provides.bundles entry must be a mapping.")
        refs.append(
            BundleRef(
                id=_text(item.get("id")),
                version=_optional_text(item.get("version")),
                source=_optional_text(item.get("source")),
            )
        )
    return refs


def _optional_text(raw: Any) -> str | None:
    """Stripped text, with unset, empty and whitespace-only values as ``None``."""
    if not raw:
        return None
    return str(raw).strip() or None


def _parse_priority(kind: str, raw: Any) -> int | None:
    if raw is None:
        return None
    if isinstance(raw, bool) or not isinstance(raw, (int, str)):
        raise BundlerError(
            f"provides.{kind} priority must be an integer, got {raw!r}."
        )
    try:
        return int(raw)
    except (TypeError, ValueError):
        raise BundlerError(
            f"provides.{kind} priority must be an integer, got {raw!r}."
        ) from None

