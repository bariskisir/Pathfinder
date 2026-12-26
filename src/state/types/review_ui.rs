use crate::foundation::Catalog;
use crate::review::{
    MergePullRequestMethod, PullRequestDetail, PullRequestState, PullRequestSummary, ReviewTarget,
};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{AppContext, Context, Entity, ScrollHandle, Window};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReviewDetailTab {
    #[default]
    Conversation,
    Files,
    Commits,
    Checks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewBranchPickerKind {
    SourceRepo,
    SourceBranch,
    TargetRepo,
    TargetBranch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineCommentDraft {
    pub path: String,
    pub line: u32,
    pub side: String,
    pub in_reply_to: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct ReviewBoardState {
    pub target: Option<ReviewTarget>,
    pub available_targets: Vec<ReviewTarget>,
    pub state_filter: PullRequestState,
    pub page: u32,
    pub has_next_page: bool,
    pub total_pages: Option<u32>,
    pub total_count: Option<u64>,
    pub applied_search: String,
    pub pull_requests: Vec<PullRequestSummary>,
    pub selected_number: Option<u64>,
    pub detail: Option<PullRequestDetail>,
    pub detail_tab: ReviewDetailTab,
    pub selected_file_idx: usize,
    pub loading: bool,
    pub detail_loading: bool,
    pub error: Option<String>,
    pub needs_token: bool,
    pub creating_pr: bool,
    pub create_pr_draft: bool,
    pub create_pr_repos: Vec<ReviewTarget>,
    pub create_pr_source_repo: String,
    pub create_pr_target_repo: String,
    pub create_pr_source: String,
    pub create_pr_target: String,
    pub create_pr_remote_branches: HashMap<String, Vec<String>>,
    pub create_pr_branches_loading: bool,
    pub create_pr_picker: Option<ReviewBranchPickerKind>,
    pub merge_panel_open: bool,
    pub merge_method: MergePullRequestMethod,
    pub delete_remote_branch: bool,
    pub inline_draft: Option<InlineCommentDraft>,
    pub return_branch: Option<String>,
}

impl Default for ReviewBoardState {
    fn default() -> Self {
        Self {
            target: None,
            available_targets: Vec::new(),
            state_filter: PullRequestState::Open,
            page: 1,
            has_next_page: false,
            total_pages: None,
            total_count: None,
            applied_search: String::new(),
            pull_requests: Vec::new(),
            selected_number: None,
            detail: None,
            detail_tab: ReviewDetailTab::Conversation,
            selected_file_idx: 0,
            loading: false,
            detail_loading: false,
            error: None,
            needs_token: false,
            creating_pr: false,
            create_pr_draft: false,
            create_pr_repos: Vec::new(),
            create_pr_source_repo: String::new(),
            create_pr_target_repo: String::new(),
            create_pr_source: String::new(),
            create_pr_target: String::new(),
            create_pr_remote_branches: HashMap::new(),
            create_pr_branches_loading: false,
            create_pr_picker: None,
            merge_panel_open: false,
            merge_method: MergePullRequestMethod::Merge,
            delete_remote_branch: false,
            inline_draft: None,
            return_branch: None,
        }
    }
}

pub struct ReviewUiInputs {
    pub has_any_auth: bool,
    pub search_input: Entity<InputState>,
    pub comment_input: Entity<TextareaState>,
    pub inline_comment_input: Entity<TextareaState>,
    pub inline_line_input: Entity<InputState>,
    pub merge_title_input: Entity<InputState>,
    pub pr_body_input: Entity<TextareaState>,
    pub list_scroll: ScrollHandle,
    pub detail_scroll: ScrollHandle,
    pub files_scroll: VirtualListScrollHandle,
    pub inline_comments_scroll: ScrollHandle,
    pub branch_picker_scroll: ScrollHandle,
    pub diff_vlist_scroll: VirtualListScrollHandle,
    pub review_gen: u64,
    pub oauth_gen: u64,
}

impl ReviewUiInputs {
    pub(crate) fn new<T: 'static>(catalog: &Catalog, window: &mut Window, cx: &mut Context<T>) -> Self {
        let search_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(catalog.t("review.search_placeholder").to_string()));
        let comment_input = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder(catalog.t("review.comment_placeholder").to_string())
        });
        let inline_comment_input = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder(catalog.t("review.inline_comment_placeholder").to_string())
        });
        let inline_line_input = cx.new(|cx| InputState::new(window, cx).placeholder("1".to_string()));
        let merge_title_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(catalog.t("review.merge_title_placeholder").to_string())
        });
        let pr_body_input = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder(catalog.t("review.create_body_placeholder").to_string())
        });
        Self {
            has_any_auth: false,
            search_input,
            comment_input,
            inline_comment_input,
            inline_line_input,
            merge_title_input,
            pr_body_input,
            list_scroll: ScrollHandle::new(),
            detail_scroll: ScrollHandle::new(),
            files_scroll: VirtualListScrollHandle::new(),
            inline_comments_scroll: ScrollHandle::new(),
            branch_picker_scroll: ScrollHandle::new(),
            diff_vlist_scroll: VirtualListScrollHandle::new(),
            review_gen: 0,
            oauth_gen: 0,
        }
    }
}
