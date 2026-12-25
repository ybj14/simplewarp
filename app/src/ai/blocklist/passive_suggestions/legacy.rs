use uuid::Uuid;
use warpui::{Entity, ModelContext, ModelHandle, SingletonEntity};

use super::static_prompt_suggestions::static_suggested_query;
use crate::network::NetworkStatus;
use crate::settings::AISettings;
use crate::terminal::event::{BlockType, UserBlockCompleted};
use crate::terminal::model::block::BlockId;
use crate::terminal::model_events::{ModelEvent, ModelEventDispatcher};
use crate::terminal::view::PromptSuggestion;

#[derive(Clone, Debug)]
pub enum PassiveSuggestionsEvent {
    PromptSuggestionsGenerated {
        prompt_suggestion: PromptSuggestion,
        block_id: BlockId,
    },
}

pub struct PassiveSuggestionsModel;

impl PassiveSuggestionsModel {
    pub fn new(
        model_event_dispatcher: &ModelHandle<ModelEventDispatcher>,
        ctx: &mut ModelContext<Self>,
    ) -> Self {
        ctx.subscribe_to_model(model_event_dispatcher, |me, _, event, ctx| {
            me.handle_model_event(event, ctx);
        });

        Self
    }

    fn handle_model_event(&mut self, event: &ModelEvent, ctx: &mut ModelContext<Self>) {
        let ModelEvent::AfterBlockCompleted(after_block_completed_event) = event else {
            return;
        };
        let BlockType::User(block_completed) = &after_block_completed_event.block_type else {
            return;
        };
        self.handle_user_block_completed(block_completed, ctx);
    }

    fn handle_user_block_completed(
        &mut self,
        block_completed: &UserBlockCompleted,
        ctx: &mut ModelContext<Self>,
    ) {
        if block_completed.was_part_of_agent_interaction {
            return;
        }

        if should_generate_prompt_suggestions(block_completed, ctx) {
            self.generate_prompt_suggestions(block_completed, ctx);
        }
    }

    fn generate_prompt_suggestions(
        &mut self,
        block_completed: &UserBlockCompleted,
        ctx: &mut ModelContext<Self>,
    ) {
        // The only prompt suggestions left come from the static local table, which needs
        // nothing but the block that just finished.
        if let Some(suggestion) = fetch_static_prompt_suggestion(block_completed) {
            ctx.emit(PassiveSuggestionsEvent::PromptSuggestionsGenerated {
                prompt_suggestion: suggestion,
                block_id: block_completed.serialized_block.id.clone(),
            });
        }
    }
}

impl Entity for PassiveSuggestionsModel {
    type Event = PassiveSuggestionsEvent;
}

fn should_generate_prompt_suggestions(
    block_completed: &UserBlockCompleted,
    ctx: &ModelContext<PassiveSuggestionsModel>,
) -> bool {
    if block_completed.command.trim().is_empty() {
        return false;
    }
    if !NetworkStatus::as_ref(ctx).is_online() {
        return false;
    }

    AISettings::as_ref(ctx).is_prompt_suggestions_enabled(ctx)
}

fn fetch_static_prompt_suggestion(block: &UserBlockCompleted) -> Option<PromptSuggestion> {
    if !block.serialized_block.exit_code.was_successful() {
        let code = block.serialized_block.exit_code.value();
        if !should_offer_diagnosis(&block.command, code) {
            return None;
        }
        return Some(PromptSuggestion {
            id: Uuid::new_v4().to_string(),
            label: Some(format!("分析失败命令（退出码 {code}）")),
            prompt: "请根据附加的命令和输出解释失败原因，给出最小修复建议。只回答，不执行命令，不修改文件。".to_owned(),
            static_prompt_suggestion_name: Some("diagnose_failed_command".to_owned()),
            should_start_new_conversation: true,
        });
    }
    static_suggested_query(&block.command)
}

// The caller already filters successful exits, including SIGINT and SIGPIPE.
fn should_offer_diagnosis(command: &str, code: i32) -> bool {
    let Some(program) = command.split_whitespace().next() else {
        return false;
    };
    code != 1
        || !matches!(
            program.rsplit('/').next(),
            Some(
                "grep" | "egrep" | "fgrep" | "rg" | "diff" | "cmp" | "test" | "[" | "[[" | "false"
            )
        )
}

#[cfg(test)]
#[path = "legacy_tests.rs"]
mod tests;
