//! Shared English / Simplified Chinese localization strings for desktop HUDs.

#[derive(Clone, Copy)]
pub struct UiStrings {
    pub is_zh: bool,
    pub island_clear: &'static str,
    pub run_prefix: &'static str,
    pub wait_prefix: &'static str,
    pub err_prefix: &'static str,
    pub all_clear: &'static str,
    pub tab_all: &'static str,
    pub tab_wait: &'static str,
    pub tab_run: &'static str,
    pub tab_pin: &'static str,
    pub ack_all: &'static str,
    pub add_repo: &'static str,
    pub prefs: &'static str,
    pub stale_label: &'static str,
    pub sound_label: &'static str,
    pub alerts_label: &'static str,
    pub subagents_label: &'static str,
    pub hidden_label: &'static str,
    pub opacity_label: &'static str,
    pub language_label: &'static str,
    pub no_repos_hint: &'static str,
    pub repos_prefix: &'static str,
    pub empty_cards: &'static str,
    pub ack: &'static str,
    pub pin: &'static str,
    pub unpin: &'static str,
    pub note: &'static str,
    pub copy: &'static str,
    pub open: &'static str,
    pub hide: &'static str,
    pub show: &'static str,
    pub pinned_tag: &'static str,
    pub footer_brand: &'static str,
    pub source_prefix: &'static str,
    pub source_all: &'static str,
    pub dark_lbl: &'static str,
    pub light_lbl: &'static str,
    pub web_lbl: &'static str,
    pub quit_lbl: &'static str,
    pub tip_run: &'static str,
    pub tip_wait: &'static str,
    pub tip_err: &'static str,
    pub tip_idle: &'static str,
    pub menu_collapse: &'static str,
    pub menu_expand: &'static str,
    pub menu_ack_all: &'static str,
    pub menu_to_dark: &'static str,
    pub menu_to_light: &'static str,
    pub menu_sound: &'static str,
    pub menu_topmost: &'static str,
    pub menu_open_web: &'static str,
    pub banner_saved_note: &'static str,
    pub banner_saved_stale: &'static str,
    pub banner_watching: &'static str,
    pub banner_copied: &'static str,
    pub pick_repo_title: &'static str,
}

impl UiStrings {
    pub const fn en() -> Self {
        Self {
            is_zh: false,
            island_clear: "All idle · Awaiting active sessions",
            run_prefix: "RUN",
            wait_prefix: "WAIT",
            err_prefix: "ERR",
            all_clear: "All clear",
            tab_all: "All",
            tab_wait: "Wait",
            tab_run: "Run",
            tab_pin: "Pin",
            ack_all: "Ack All",
            add_repo: "+Repo",
            prefs: "Prefs",
            stale_label: "Stale (min):",
            sound_label: "Sound",
            alerts_label: "Alerts",
            subagents_label: "Subagents",
            hidden_label: "Hidden",
            opacity_label: "Opacity:",
            language_label: "Language:",
            no_repos_hint: "No local Git repositories watched yet (+Repo to add).",
            repos_prefix: "Repos:",
            empty_cards: "All clear. No matching active contexts.",
            ack: "Ack",
            pin: "Pin",
            unpin: "Unpin",
            note: "Note",
            copy: "Copy",
            open: "Open",
            hide: "Hide",
            show: "Show",
            pinned_tag: "Pinned",
            footer_brand: "Dynamic Island",
            source_prefix: "Source:",
            source_all: "All",
            dark_lbl: "Dark",
            light_lbl: "Light",
            web_lbl: "Web",
            quit_lbl: "Quit",
            tip_run: "Run",
            tip_wait: "Wait",
            tip_err: "Err",
            tip_idle: "Idle",
            menu_collapse: "Collapse to Dynamic Island",
            menu_expand: "Expand Desktop Panel",
            menu_ack_all: "Acknowledge All Waiting",
            menu_to_dark: "Switch to Dark Mode",
            menu_to_light: "Switch to White Mode",
            menu_sound: "Toggle Sound",
            menu_topmost: "Toggle Always on Top",
            menu_open_web: "Open Web View (Browser)",
            banner_saved_note: "Saved NEXT parking note",
            banner_saved_stale: "Updated stale reminder minutes",
            banner_watching: "Watching",
            banner_copied: "Copied handoff",
            pick_repo_title: "Select Git repository folder to watch",
        }
    }

    pub const fn zh_cn() -> Self {
        Self {
            is_zh: true,
            island_clear: "全部空闲 · 等待新会话",
            run_prefix: "运行",
            wait_prefix: "等待",
            err_prefix: "异常",
            all_clear: "全部就绪",
            tab_all: "全部",
            tab_wait: "等待",
            tab_run: "运行",
            tab_pin: "置顶",
            ack_all: "全部确认",
            add_repo: "+仓库",
            prefs: "设置",
            stale_label: "超时(分):",
            sound_label: "提示音",
            alerts_label: "弹窗通知",
            subagents_label: "子代理",
            hidden_label: "已隐藏",
            opacity_label: "透明度:",
            language_label: "语言:",
            no_repos_hint: "尚未添加本地 Git 仓库（点击 +仓库 添加）。",
            repos_prefix: "仓库:",
            empty_cards: "当前无匹配的活动会话。",
            ack: "确认",
            pin: "置顶",
            unpin: "取消置顶",
            note: "备注",
            copy: "复制",
            open: "打开",
            hide: "隐藏",
            show: "显示",
            pinned_tag: "已置顶",
            footer_brand: "灵动岛",
            source_prefix: "来源:",
            source_all: "全部",
            dark_lbl: "深色",
            light_lbl: "浅色",
            web_lbl: "网页",
            quit_lbl: "退出",
            tip_run: "运行",
            tip_wait: "等待",
            tip_err: "异常",
            tip_idle: "空闲",
            menu_collapse: "收起为灵动岛",
            menu_expand: "展开桌面面板",
            menu_ack_all: "全部确认等待",
            menu_to_dark: "切换深色模式",
            menu_to_light: "切换浅色模式",
            menu_sound: "切换提示音",
            menu_topmost: "切换窗口置顶",
            menu_open_web: "在浏览器中打开",
            banner_saved_note: "已保存下一步备注",
            banner_saved_stale: "已更新超时提醒阈值",
            banner_watching: "已监控仓库",
            banner_copied: "已复制交接摘要",
            pick_repo_title: "选择要监控的本地 Git 仓库目录",
        }
    }

    pub fn for_lang(lang: &str) -> Self {
        if lang == "zh-CN" {
            Self::zh_cn()
        } else {
            Self::en()
        }
    }

    pub fn format_island_summary(&self, running: usize, waiting: usize, error: usize) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.is_zh {
            if running > 0 {
                parts.push(format!("{running} 运行中"));
            }
            if waiting > 0 {
                parts.push(format!("{waiting} 等待中"));
            }
            if error > 0 {
                parts.push(format!("{error} 异常"));
            }
        } else {
            if running > 0 {
                parts.push(format!("{running} running"));
            }
            if waiting > 0 {
                parts.push(format!("{waiting} waiting"));
            }
            if error > 0 {
                parts.push(format!("{error} error"));
            }
        }
        if parts.is_empty() {
            self.island_clear.to_string()
        } else {
            parts.join("  ·  ")
        }
    }

    pub fn format_overdue(&self, mins: i64) -> String {
        if self.is_zh {
            format!("{mins}分+")
        } else {
            format!("{mins}m+")
        }
    }

    pub fn format_show_more(&self, overflow: usize) -> String {
        if self.is_zh {
            format!("展开其余 {overflow} 项")
        } else {
            format!("Show {overflow} more")
        }
    }

    pub fn format_age(&self, updated_at: f64, server_time: f64) -> String {
        let diff = (server_time - updated_at).max(0.0) as u64;
        if self.is_zh {
            if diff < 60 {
                "<1分".into()
            } else if diff < 3600 {
                format!("{}分", diff / 60)
            } else if diff < 86400 {
                format!("{}时", diff / 3600)
            } else {
                format!("{}天", diff / 86400)
            }
        } else if diff < 60 {
            "<1m".into()
        } else if diff < 3600 {
            format!("{}m", diff / 60)
        } else if diff < 86400 {
            format!("{}h", diff / 3600)
        } else {
            format!("{}d", diff / 86400)
        }
    }
}
