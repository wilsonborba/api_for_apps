# src/core/settings.py


from typing import Dict, List, Tuple
from functools import lru_cache

from dotenv import load_dotenv
from pydantic import Field, model_validator
from pydantic_settings import BaseSettings, SettingsConfigDict

from src.domain.models.db_config_model import DatabaseConfig

load_dotenv()  # Loads .env file


class Settings(BaseSettings):
    # Existing local .env files can contain retired Firebase/development keys;
    # ignore those rather than turning a non-secret compatibility setting into
    # a startup failure.
    model_config = SettingsConfigDict(env_file=".env", extra="ignore")
    # API
    API_ADMIN_KEY_NAME: str = "Authorization"
    API_KEY_SECRET: str  # Will be loaded from .env
    DEFAULT_DB_HOST: str
    DEFAULT_DB_PORT: int
    DEFAULT_DB_USER: str
    DEFAULT_DB_PASSWORD: str
    DEFAULT_DB_NAME: str
    DEFAULT_DB_SSLMODE: str = "require"  # Default SSL mode for PostgreSQL
    # Supabase is the only runtime identity provider.  The Firebase fields in
    # older database rows remain a schema compatibility concern, not an auth
    # integration.
    AUTH_PROVIDER: str = "supabase"
    SUPABASE_URL: str = ""
    SUPABASE_PROJECT_REF: str = ""
    # Server-only credential. Frontends never communicate with Supabase.
    SUPABASE_SECRET_KEY: str
    # Service credential used only for gateway -> Certifications API calls.
    CERTIFICATIONS_SERVICE_KEY: str
    FERNET_KEY_SECRET: str  # Secret key for Fernet encryption, loaded from .env

    # private server key for fernet encryption/decryption
    SERVER_FERNET_KEY_SECRET: str  # Secret key for Fernet encryption, loaded

    # cookies key name
    HTTP_ONLY_COOKIE_KEY_NAME: str = "sid"
    CSRF_COOKIE_KEY_NAME: str = "csrf"

    # REDIS
    REDIS_URL: str = "redis://127.0.0.1:6379/0"
    REDIS_NAMESPACE: str = "api_for_apps:"

    # Support tickets document store. Reuses hippocampus's own CouchDB server
    # (see hippocampus's HIPPOCAMPUS_COUCHDB_* settings) in a database
    # dedicated to tickets, never hippocampus's own memories database.
    # Left blank, the document store degrades to an in-memory fallback:
    # PostgreSQL's support_tickets index remains authoritative either way.
    SUPPORT_COUCHDB_URL: str = ""
    SUPPORT_COUCHDB_USERNAME: str = ""
    SUPPORT_COUCHDB_PASSWORD: str = ""
    SUPPORT_COUCHDB_DATABASE: str = "support_tickets"

    # Telemetry client errors document store.
    TELEMETRY_COUCHDB_URL: str = ""
    TELEMETRY_COUCHDB_USERNAME: str = ""
    TELEMETRY_COUCHDB_PASSWORD: str = ""
    TELEMETRY_COUCHDB_DATABASE: str = "client_errors"

    # FSM's Media API uses a private per-application bearer key, same
    # protocol certifications_api already uses for study-source uploads
    # (see FsmMediaAdapter). This is api_for_apps's own app registration
    # ("api_for_apps"), used only for support-ticket attachments. Loaded only
    # from `.env`; no frontend is ever given the credential.
    FSM_MEDIA_ENDPOINT: str = "http://198.51.100.10:8484"
    FSM_APP_NAME: str = "api_for_apps"
    FSM_APP_KEY: str | None = None

    # redis cache prefix
    CACHE_AUTH_PREFIX: str = "exchange_auth_app"
    EXCHANGE_ARTIFACT_PREFIX: str = "exchange_artifact"
    OAUTH_STATE_PREFIX: str = "oauth_state"
    SESSION_TTL_SECONDS: int = 60 * 60 * 25
    CSRF_TTL_SECONDS: int = 60 * 60 * 24
    EXCHANGE_ARTIFACT_TTL_SECONDS: int = 60
    DEFAULT_EXCHANGE_APP: str = "certifications"
    EXCHANGE_ALLOWED_APPS: Tuple[str, ...] = ("certifications", "cortex", "asodya-domain", "reports")
    # Browser origins permitted to redeem an app's short-lived exchange
    # artifact. This is a server-owned allowlist, not frontend context.
    APP_EXCHANGE_ORIGINS: Dict[str, Tuple[str, ...]] = {
        "certifications": (
            "http://localhost:8102",
            "http://127.0.0.1:8102",
            "http://198.51.100.10:8102",
            "http://172.20.10.4:8102",
            "http://198.51.100.10:8102",
            "http://172.17.0.1:8102",
            "https://certifications.asodya.com",
        ),
        # certifications' web build always serves from a fixed LAN port
        # (8102), so its dev origins can be hardcoded above. Cortex's web
        # build (`flutter run -d chrome`) has no fixed dev port unless one
        # is pinned with `--web-port`, so its local origin cannot be
        # guessed here: it is loaded from CORTEX_WEB_LOCAL_ORIGIN (see
        # below) and merged in by `_add_cortex_local_exchange_origin`.
        "cortex": (
            "http://localhost:8105",
            "http://127.0.0.1:8105",
            "http://198.51.100.10:8105",
            "http://172.20.10.4:8105",
            "http://198.51.100.10:8105",
            "http://172.17.0.1:8105",
            "https://cortex.asodya.com",
        ),
        # Reports' web build serves from a fixed LAN port (8110) in development;
        # production is reports.asodya.com on Cloudflare Pages.
        "reports": (
            "http://localhost:8110",
            "http://127.0.0.1:8110",
            "http://198.51.100.10:8110",
            "http://172.20.10.4:8110",
            "http://198.51.100.10:8110",
            "http://172.17.0.1:8110",
            "https://reports.asodya.com",
        ),
        # asodya-domain's web build always serves from a fixed LAN port (8106),
        # chosen to avoid colliding with the auth app's own :8100. In
        # production it is served from the apex asodya.com domain itself
        # (this ecosystem's root product).
        "asodya-domain": (
            "http://localhost:8106",
            "http://127.0.0.1:8106",
            "http://198.51.100.10:8106",
            "http://172.20.10.4:8106",
            "http://198.51.100.10:8106",
            "http://172.17.0.1:8106",
            "https://asodya.com",
            "https://www.asodya.com",
        ),
    }
    # Optional override for custom Cortex Web App local dev origin.
    CORTEX_WEB_LOCAL_ORIGIN: str = ""

    @model_validator(mode="after")
    def _add_cortex_local_exchange_origin(self) -> "Settings":
        if self.CORTEX_WEB_LOCAL_ORIGIN:
            cortex_origins = self.APP_EXCHANGE_ORIGINS.get("cortex", ())
            if self.CORTEX_WEB_LOCAL_ORIGIN not in cortex_origins:
                self.APP_EXCHANGE_ORIGINS["cortex"] = cortex_origins + (
                    self.CORTEX_WEB_LOCAL_ORIGIN,
                )
        return self

    # Runtime mode is selected by the development/production launch script.
    environment: str = "development"
    ASODYA_MAIN_DOMAIN: str = "asodya.com"
    AUTH_APP_LOCAL_URL: str = "http://198.51.100.10:8100"
    AUTH_APP_PROD_URL: str = "https://auth.asodya.com"
    COOKIE_DOMAIN_PROD: str = ".asodya.com"

    # Public proxy routes (app -> method -> path patterns). Adding another
    # app/route here does not weaken the authenticated generic proxy.
    PUBLIC_PROXY_ROUTES: Dict[str, Dict[str, List[str]]] = {
        "certifications": {
            "GET": ["/quiz/certifications/*"],
            "HEAD": ["/quiz/certifications/*"],
            "OPTIONS": ["/quiz/certifications/*"],
            "POST": ["/waitlist"],
        },
        # NOTE: these patterns are matched (and forwarded upstream) against
        # the path AFTER the gateway's own "/{app}/v1" anchor is stripped —
        # domain_api's routes have no /v1 of their own (see domain_api
        # fix/strip-v1-prefix-gateway-routes), so neither do these patterns.
        "domain": {
            "GET": ["/landing", "/projects", "/projects/*", "/search*", "/system/health"],
        },
        "wilson_borba": {
            "GET": [
                "/content",
                "/content*",
                "/profile",
                "/profile*",
                "/experiences",
                "/experiences/*",
                "/educations",
                "/educations/*",
                "/skills",
                "/skills/*",
                "/projects",
                "/projects/*",
                "/certifications",
                "/certifications/*",
                "/documents",
                "/documents/*",
                "/media/*",
                "/contact",
                "/contact*",
                "/system/health",
            ],
            "HEAD": ["/*"],
            "OPTIONS": ["/*"],
        },
        "reports": {
            # Public landing/catalog reads. Report data, datasets, and admin
            # routes remain protected by FORCE_AUTH_PROXY_ROUTES and
            # ADMIN_PROTECTED_PROXY_ROUTES below.
            "GET": [
                "/health",
                "/ready",
                "/catalog",
                "/projects",
                "/projects/*",
                "/projects/*/theme",
                "/site",
                "/stats",
                "/docs",
                "/openapi.json",
                "/scalar",
            ],
            "HEAD": [
                "/health",
                "/ready",
                "/catalog",
                "/projects",
                "/projects/*",
                "/projects/*/theme",
                "/site",
                "/stats",
                "/docs",
                "/openapi.json",
                "/scalar",
            ],
            "OPTIONS": ["/*"],
        },
    }

    # Checked before PUBLIC_PROXY_ROUTES: a path matching here always
    # requires a plain authenticated session (verify_auth), even if it
    # would otherwise also match a public glob above. This is how
    # `/projects/{slug}/files` stays protected despite living under the
    # public `/projects/*` prefix used for the project detail route.
    FORCE_AUTH_PROXY_ROUTES: Dict[str, Dict[str, List[str]]] = {
        "domain": {
            "GET": ["/projects/*/files", "/projects/*/files/*", "/legal/status"],
            "POST": ["/legal/accept"],
        },
        "reports": {
            "GET": ["/projects/*/reports/*", "/projects/*/datasets/*"],
        },
    }
    PUBLIC_PROXY_ALLOWED_METHODS: Tuple[str, ...] = ("GET", "HEAD", "OPTIONS")
    OAUTH_PROVIDERS: Tuple[str, ...] = ("google", "github", "microsoft", "azure")

    # cortex_api proxy target.
    CORTEX_API_HOST: str = "localhost"
    CORTEX_API_PORT: int = 8003

    # domain_api proxy target (issue #28).
    DOMAIN_API_PORT: int = 8104

    # wilson_borba_api proxy target.
    WILSON_BORBA_API_PORT: int = 8107
    REPORTS_API_PORT: int = 8109

    # Mutating routes (POST/PUT/PATCH/DELETE) that require an administrator
    # (X-API-KEY or session access_level == 1) rather than just any
    # authenticated session. Checked before PUBLIC_PROXY_ROUTES.
    ADMIN_PROTECTED_PROXY_ROUTES: Dict[str, Dict[str, List[str]]] = {
        "domain": {
            "POST": [
                "/projects",
                "/projects/*/files",
                "/projects/*/image",
                "/categories",
                "/flutter-icons",
                "/system/sync-stats",
                "/system/sync-stats/*",
            ],
            "PUT": ["/projects/*"],
            "PATCH": ["/projects/*"],
            "DELETE": ["/projects/*"],
        },
        "wilson_borba": {
            "POST": ["/*"],
            "PUT": ["/*"],
            "PATCH": ["/*"],
            "DELETE": ["/*"],
        },
        "reports": {
            "POST": ["/projects/*/admin/*"],
            "PUT": ["/projects/*/admin/*"],
            "PATCH": ["/projects/*/admin/*"],
            "DELETE": ["/projects/*/admin/*"],
        },
    }

    @property
    def auth_app_callback_url(self) -> str:
        base_url = self.AUTH_APP_LOCAL_URL if self.development_mode else self.AUTH_APP_PROD_URL
        return f"{base_url}/callback"

    @property
    def auth_app_reset_url(self) -> str:
        base_url = self.AUTH_APP_LOCAL_URL if self.development_mode else self.AUTH_APP_PROD_URL
        return f"{base_url}/reset-password"

    @property
    def development_mode(self) -> bool:
        return self.environment.lower() in {"development", "dev", "local"}

    @property
    def default_db(self) -> DatabaseConfig:
        return DatabaseConfig(
            dialect="postgresql",
            username=self.DEFAULT_DB_USER,
            password=self.DEFAULT_DB_PASSWORD,
            host=self.DEFAULT_DB_HOST,
            port=self.DEFAULT_DB_PORT,
            database=self.DEFAULT_DB_NAME,
            options={"sslmode": self.DEFAULT_DB_SSLMODE},
        )

    # Schema related settings

    class AvailableApps:
        api = "/api"
        certifications = "/certifications"
        cortex = "/cortex"
        reports = "/reports"

    @property
    def available_apps(self) -> AvailableApps:
        return self.AvailableApps()


# Singleton
@lru_cache()
def app_settings() -> Settings:
    return Settings()
