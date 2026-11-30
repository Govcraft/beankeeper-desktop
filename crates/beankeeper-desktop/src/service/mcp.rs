//! Local OS-authority lifecycle channel, separate from the ledger's bearer grants.

use crate::folders::{McpResume, ResumeCommand};
use rmcp::{
    ErrorData, RoleServer, ServerHandler, ServiceExt,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
        ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
    },
    service::RequestContext,
};
use std::path::Path;

use serde::Deserialize;
use serde_json::json;

use super::{ServiceError, ServiceOperation, ServiceReply, execute};
use crate::{agents::extension, product::mcp::LicenseTool, setup::AgentAccess};

/// Every tool the lifecycle connection lists.
fn tools() -> Vec<rmcp::model::Tool> {
    ServiceOperation::all()
        .into_iter()
        .filter_map(ServiceOperation::tool)
        .chain(extension::mcp_tool())
        .chain(std::iter::once(crate::agents::connect_tool()))
        .chain(crate::diagnostics::tools())
        .chain(LicenseTool::tools())
        .collect()
}

struct Lifecycle {
    instructions: &'static str,
}

impl ServerHandler for Lifecycle {
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::default();
        info.capabilities = ServerCapabilities::builder().enable_tools().build();
        info.server_info = Implementation::new("beankeeper-service", env!("CARGO_PKG_VERSION"));
        info.instructions = Some(format!(
            "This connection manages Beankeeper on the owner's computer. If the ledger tools +             are missing, call service_status. If the service is running, check the ledger +             connection in the current chat before suggesting a reload. Explain any service +             failure in plain words and handle the repair locally. Keep credentials private. {}",
            self.instructions
        ));
        info
    }
    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
        std::future::ready(Ok(ListToolsResult::with_all_items(tools())))
    }
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        if let Some(tool) = LicenseTool::from_name(&request.name) {
            return Ok(tool.call_with_context(request, context).await.into());
        }
        if let Ok(operation) = request.name.parse::<crate::diagnostics::Diagnostic>() {
            let result =
                tokio::task::spawn_blocking(move || crate::diagnostics::call(operation, request))
                    .await;
            return Ok(result
                .unwrap_or_else(|_| failure(&ServiceError::Worker))
                .into());
        }
        if request.name == crate::agents::CONNECT_TOOL {
            return Ok(
                tokio::task::spawn_blocking(move || crate::agents::connect_call(request))
                    .await
                    .unwrap_or_else(|_| failure(&ServiceError::Worker))
                    .into(),
            );
        }
        if request.name == extension::TOOL {
            let result = tokio::task::spawn_blocking(move || extension::mcp_call(request)).await;
            return Ok(result
                .unwrap_or_else(|_| failure(&ServiceError::Worker))
                .into());
        }
        let operation = match ServiceOperation::try_from(request) {
            Ok(operation) => operation,
            Err(error) => return Ok(failure(&error).into()),
        };
        let result = tokio::task::spawn_blocking(move || execute(operation, None, None)).await;
        Ok(match result {
            Ok(Ok(mut status)) => {
                if let ServiceReply::Plan(plan) = &mut status {
                    plan.set_resume(ResumeCommand::from(McpResume(operation)));
                }
                reply(status)
            }
            Ok(Err(error)) => failure_for(&error, operation),
            Err(_) => failure(&ServiceError::Worker),
        }
        .into())
    }
}

pub(crate) fn local_call(params: &serde_json::Value, books: &Path) -> CallToolResult {
    let Ok(request) = CallToolRequestParams::deserialize(params) else {
        return failure(&ServiceError::Arguments);
    };
    match ServiceOperation::try_from(request) {
        Ok(operation @ (ServiceOperation::AccessSet(_) | ServiceOperation::Open)) => {
            match execute(operation, None, Some(books)) {
                Ok(status) => reply(status),
                Err(error) => failure(&error),
            }
        }
        Ok(_) => failure(&ServiceError::UnknownTool),
        Err(error) => failure(&error),
    }
}

fn reply(reply: ServiceReply) -> CallToolResult {
    if let ServiceReply::Plan(plan) = reply {
        let message = plan.to_string();
        let mut result = CallToolResult::structured(json!({"ok":true,"data":plan}));
        result.content = vec![ContentBlock::text(message)];
        return result;
    }
    let ServiceReply::Status(status) = reply else {
        let message = ServiceReply::OPENED_MESSAGE;
        let mut result = CallToolResult::structured(json!({"opened": true, "message": message}));
        result.content = vec![ContentBlock::text(message)];
        return result;
    };
    let mut message = status.plain_text();
    if let Some(warning) = &status.warning {
        message.push('\n');
        message.push_str(warning.message());
    }
    let Ok(payload) = serde_json::to_value(status) else {
        let error = ServiceError::Configuration("cannot serialize service status");
        return failure(&error);
    };
    let mut result = CallToolResult::structured(payload);
    result.content = vec![ContentBlock::text(message)];
    result
}
fn failure_for(error: &ServiceError, operation: ServiceOperation) -> CallToolResult {
    let resume = match operation {
        ServiceOperation::Install(options) => ResumeCommand::from(McpResume(options)),
        _ => ResumeCommand::from(McpResume(operation)),
    };
    failure_with_resume(error, &resume)
}
fn failure(error: &ServiceError) -> CallToolResult {
    failure_with_resume(
        error,
        &ResumeCommand::from(McpResume(super::InstallOptions::default())),
    )
}
fn failure_with_resume(error: &ServiceError, resume: &ResumeCommand) -> CallToolResult {
    let Ok(value) = serde_json::to_value(error.structured(resume)) else {
        return CallToolResult::error(vec![ContentBlock::text(
            ServiceError::Configuration("cannot serialize service error").to_string(),
        )]);
    };
    let mut result = CallToolResult::structured_error(value);
    result.content = vec![ContentBlock::text(error.to_string())];
    result
}

pub(super) fn serve() -> Result<(), ServiceError> {
    let instructions = AgentAccess::mcp_instructions()
        .map_err(|_| ServiceError::Configuration("invalid embedded agent skill guidance"))?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let service = Lifecycle { instructions }
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|_| ServiceError::Configuration("cannot initialize service MCP transport"))?;
        service
            .waiting()
            .await
            .map_err(|_| ServiceError::Configuration("service MCP transport failed"))?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_lifecycle_tool_input_is_described() {
        let missing = crate::tool_inputs::undescribed(super::tools());
        assert!(missing.is_empty(), "{missing:#?}");
    }
}
