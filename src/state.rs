//! Shared application state.

use crate::config::AppConfig;
use crate::template_engine::TemplateEngine;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    /// The REQUEST pool (kanban t_dd1da2d2): the non-owner role, scoped per checkout from
    /// `crate::db::SCOPE` and fail-closed outside a scope. Every handler reading `state.db`
    /// runs in the tenant or service scope its request's middleware declared.
    pub db: PgPool,
    /// The SYSTEM pool: the same non-owner role, but every connection is always in the service
    /// scope (`app.service='on'`). Background workers and boot backfills — work with no request
    /// behind it — read through this one, because an unscoped connection would fail closed and
    /// read nothing.
    pub service_db: PgPool,
    pub config: AppConfig,
    pub template_engine: std::sync::Arc<std::sync::Mutex<TemplateEngine>>,
    pub mcp_door: std::sync::Arc<mcp_door::Door>,
}

impl AppState {
    pub fn new(db: PgPool, service_db: PgPool, config: AppConfig) -> Self {
        let mut engine = TemplateEngine::new();
        engine.load_all();
        // The MCP door is built once at startup and fails closed: an invalid registry (a
        // half-annotated tool) refuses boot rather than serve a broken door (kanban t_6a165e41).
        // It reads through the SERVICE pool: the MCP door serves system/operator callers and has
        // no tenant behind it.
        let mcp_door = std::sync::Arc::new(
            crate::mcp::build_door(service_db.clone())
                .expect("MCP door registry is invalid — refusing to start"),
        );
        Self {
            db,
            service_db,
            config,
            template_engine: std::sync::Arc::new(std::sync::Mutex::new(engine)),
            mcp_door,
        }
    }

    /// This state as the system context: `db` replaced by the service pool. For work with no
    /// request behind it (background sweeps started from a cloned `AppState`).
    pub fn service(&self) -> Self {
        Self {
            db: self.service_db.clone(),
            service_db: self.service_db.clone(),
            config: self.config.clone(),
            template_engine: self.template_engine.clone(),
            mcp_door: self.mcp_door.clone(),
        }
    }
}
