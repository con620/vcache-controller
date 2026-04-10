use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Locale {
    #[default]
    English,
    Japanese,
    Chinese,
}

impl Locale {
    pub fn label(&self) -> &'static str {
        match self {
            Locale::English => "English",
            Locale::Japanese => "日本語",
            Locale::Chinese => "中文",
        }
    }

    pub fn all() -> &'static [Locale] {
        &[Locale::English, Locale::Japanese, Locale::Chinese]
    }

    /// Detect from Windows system locale
    pub fn detect_system() -> Self {
        #[cfg(target_os = "windows")]
        {
            let lang = std::env::var("LANG")
                .or_else(|_| std::env::var("LANGUAGE"))
                .unwrap_or_default()
                .to_lowercase();

            if lang.starts_with("ja") {
                return Locale::Japanese;
            }
            if lang.starts_with("zh") {
                return Locale::Chinese;
            }

            // Try Windows UI language via GetUserDefaultUILanguage
            unsafe {
                let langid = windows::Win32::Globalization::GetUserDefaultUILanguage();
                let primary = langid & 0x3FF;
                match primary {
                    0x11 => return Locale::Japanese, // Japanese
                    0x04 => return Locale::Chinese,  // Chinese
                    _ => {}
                }
            }
        }
        Locale::English
    }
}

// --- Text keys ---

pub struct T;

impl T {
    // App
    pub fn app_title(l: Locale) -> &'static str {
        match l {
            Locale::English => "vcache-controller",
            Locale::Japanese => "vcache-controller",
            Locale::Chinese => "vcache-controller",
        }
    }

    // Welcome screen
    pub fn welcome_title(l: Locale) -> &'static str {
        match l {
            Locale::English => "Welcome",
            Locale::Japanese => "ようこそ",
            Locale::Chinese => "欢迎",
        }
    }

    pub fn hardware_detected(l: Locale) -> &'static str {
        match l {
            Locale::English => "Hardware detected!",
            Locale::Japanese => "ハードウェア検出完了!",
            Locale::Chinese => "硬件检测完成!",
        }
    }

    pub fn config_all_vcache(l: Locale) -> &'static str {
        match l {
            Locale::English => "All cores have V-Cache",
            Locale::Japanese => "全コアV-Cache",
            Locale::Chinese => "所有核心均有V-Cache",
        }
    }

    pub fn config_vcache_detected(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache CCD detected",
            Locale::Japanese => "V-Cache CCD検出済み",
            Locale::Chinese => "已检测到V-Cache CCD",
        }
    }

    pub fn welcome_message(l: Locale) -> &'static str {
        match l {
            Locale::English => "Register games to maximize V-Cache performance.",
            Locale::Japanese => "ゲームやアプリを登録して、V-Cacheの恩恵を最大限に活用しましょう。",
            Locale::Chinese => "注册游戏以最大化V-Cache性能。",
        }
    }

    pub fn btn_start(l: Locale) -> &'static str {
        match l {
            Locale::English => "Get Started",
            Locale::Japanese => "始める",
            Locale::Chinese => "开始",
        }
    }

    // Main window
    pub fn game_list(l: Locale) -> &'static str {
        match l {
            Locale::English => "Game List",
            Locale::Japanese => "ゲームリスト",
            Locale::Chinese => "游戏列表",
        }
    }

    pub fn items(l: Locale) -> &'static str {
        match l {
            Locale::English => "items",
            Locale::Japanese => "件",
            Locale::Chinese => "项",
        }
    }

    pub fn priority_hint(l: Locale) -> &'static str {
        match l {
            Locale::English => "* Top of list gets V-Cache priority",
            Locale::Japanese => "※ リスト上位のゲームが優先されます",
            Locale::Chinese => "※ 列表顶部的游戏优先获得V-Cache",
        }
    }

    pub fn conflict_warning(l: Locale) -> &'static str {
        match l {
            Locale::English => "Multiple games running simultaneously",
            Locale::Japanese => "複数ゲームが同時に起動しています",
            Locale::Chinese => "多个游戏同时运行中",
        }
    }

    pub fn status_active(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache Active",
            Locale::Japanese => "V-Cache動作中",
            Locale::Chinese => "V-Cache已启用",
        }
    }

    pub fn status_waiting(l: Locale) -> &'static str {
        match l {
            Locale::English => "(waiting)",
            Locale::Japanese => "(待機中)",
            Locale::Chinese => "(等待中)",
        }
    }

    pub fn status_not_found(l: Locale) -> &'static str {
        match l {
            Locale::English => "(not found)",
            Locale::Japanese => "(見つかりません)",
            Locale::Chinese => "(未找到)",
        }
    }

    pub fn status_not_running(l: Locale) -> &'static str {
        match l {
            Locale::English => "(not running)",
            Locale::Japanese => "(未起動)",
            Locale::Chinese => "(未运行)",
        }
    }

    pub fn status_released(l: Locale) -> &'static str {
        match l {
            Locale::English => "(released)",
            Locale::Japanese => "(解除済み)",
            Locale::Chinese => "(已释放)",
        }
    }

    pub fn btn_reapply(l: Locale) -> &'static str {
        match l {
            Locale::English => "Re-apply",
            Locale::Japanese => "再適用",
            Locale::Chinese => "重新应用",
        }
    }

    pub fn status_paused(l: Locale) -> &'static str {
        match l {
            Locale::English => "(paused)",
            Locale::Japanese => "(一時停止)",
            Locale::Chinese => "(已暂停)",
        }
    }

    pub fn btn_apply_vcache(l: Locale) -> &'static str {
        match l {
            Locale::English => "Apply V-Cache",
            Locale::Japanese => "キャッシュ適用",
            Locale::Chinese => "应用V-Cache",
        }
    }

    pub fn log_paused(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache paused",
            Locale::Japanese => "V-Cache一時停止",
            Locale::Chinese => "V-Cache已暂停",
        }
    }

    pub fn log_resumed(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache resumed",
            Locale::Japanese => "V-Cache再開",
            Locale::Chinese => "V-Cache已恢复",
        }
    }

    pub fn btn_release_all(l: Locale) -> &'static str {
        match l {
            Locale::English => "Release V-Cache",
            Locale::Japanese => "キャッシュ解放",
            Locale::Chinese => "释放V-Cache",
        }
    }

    pub fn btn_release(l: Locale) -> &'static str {
        match l {
            Locale::English => "Release",
            Locale::Japanese => "解除",
            Locale::Chinese => "释放",
        }
    }

    pub fn btn_add_app(l: Locale) -> &'static str {
        match l {
            Locale::English => "+ Add App",
            Locale::Japanese => "+ アプリを追加",
            Locale::Chinese => "+ 添加应用",
        }
    }

    pub fn search_hint(l: Locale) -> &'static str {
        match l {
            Locale::English => "Filter by process name. Use '+ Add App' for unlisted games.",
            Locale::Japanese => {
                "プロセス名で絞り込み。一覧にないゲームは「+ アプリを追加」から.exeを指定"
            }
            Locale::Chinese => "按进程名筛选。未列出的游戏请使用「+ 添加应用」指定.exe",
        }
    }

    pub fn running_processes(l: Locale) -> &'static str {
        match l {
            Locale::English => "Running Processes (unregistered)",
            Locale::Japanese => "起動中のプロセス(未登録)",
            Locale::Chinese => "运行中的进程(未注册)",
        }
    }

    pub fn btn_register(l: Locale) -> &'static str {
        match l {
            Locale::English => "Register",
            Locale::Japanese => "登録",
            Locale::Chinese => "注册",
        }
    }

    pub fn log_title(l: Locale) -> &'static str {
        match l {
            Locale::English => "Log",
            Locale::Japanese => "ログ",
            Locale::Chinese => "日志",
        }
    }

    pub fn file_dialog_filter(l: Locale) -> &'static str {
        match l {
            Locale::English => "Executable",
            Locale::Japanese => "実行ファイル",
            Locale::Chinese => "可执行文件",
        }
    }

    pub fn vm_warning(l: Locale) -> &'static str {
        match l {
            Locale::English => "Virtual environment detected - may not work correctly",
            Locale::Japanese => "仮想環境では正確に動作しない可能性があります",
            Locale::Chinese => "检测到虚拟环境 - 可能无法正常工作",
        }
    }

    pub fn unsupported_cpu(l: Locale) -> &'static str {
        match l {
            Locale::English => {
                "Unsupported CPU - V-Cache cores not detected. Affinity will not be applied."
            }
            Locale::Japanese => {
                "非対応CPU - V-Cacheコアが検出できません。アフィニティは適用されません。"
            }
            Locale::Chinese => "不支持的CPU - 未检测到V-Cache核心。将不会应用亲和性。",
        }
    }

    pub fn language(l: Locale) -> &'static str {
        match l {
            Locale::English => "Language",
            Locale::Japanese => "言語",
            Locale::Chinese => "语言",
        }
    }

    // Log messages
    pub fn log_started(l: Locale) -> &'static str {
        match l {
            Locale::English => "Started",
            Locale::Japanese => "起動完了",
            Locale::Chinese => "已启动",
        }
    }

    pub fn log_detected(l: Locale) -> &'static str {
        match l {
            Locale::English => "Detected",
            Locale::Japanese => "検出",
            Locale::Chinese => "检测到",
        }
    }

    pub fn log_vcache_applied(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache applied to",
            Locale::Japanese => "にV-Cache適用",
            Locale::Chinese => "已将V-Cache应用于",
        }
    }

    pub fn log_vcache_released(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache released from",
            Locale::Japanese => "のV-Cache解放",
            Locale::Chinese => "已从以下释放V-Cache",
        }
    }

    pub fn log_exited(l: Locale) -> &'static str {
        match l {
            Locale::English => "Exited",
            Locale::Japanese => "終了",
            Locale::Chinese => "已退出",
        }
    }

    pub fn log_registered(l: Locale) -> &'static str {
        match l {
            Locale::English => "Registered",
            Locale::Japanese => "を登録",
            Locale::Chinese => "已注册",
        }
    }

    pub fn log_access_denied(l: Locale) -> &'static str {
        match l {
            Locale::English => "Access denied - run as administrator",
            Locale::Japanese => "権限不足 - 管理者権限で再起動してください",
            Locale::Chinese => "权限不足 - 请以管理员身份运行",
        }
    }

    pub fn log_apply_failed(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache apply failed",
            Locale::Japanese => "V-Cache適用に失敗",
            Locale::Chinese => "V-Cache应用失败",
        }
    }

    // Notifications
    pub fn notify_applied_title(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache Optimized",
            Locale::Japanese => "V-Cache最適化",
            Locale::Chinese => "V-Cache已优化",
        }
    }

    pub fn notify_released_title(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache Released",
            Locale::Japanese => "V-Cache解放",
            Locale::Chinese => "V-Cache已释放",
        }
    }

    pub fn notify_error_title(l: Locale) -> &'static str {
        match l {
            Locale::English => "vcache-controller Error",
            Locale::Japanese => "vcache-controller エラー",
            Locale::Chinese => "vcache-controller 错误",
        }
    }

    // Tray
    pub fn tray_open_window(l: Locale) -> &'static str {
        match l {
            Locale::English => "Open Window",
            Locale::Japanese => "ウィンドウを開く",
            Locale::Chinese => "打开窗口",
        }
    }

    pub fn tray_release_all(l: Locale) -> &'static str {
        match l {
            Locale::English => "Release All",
            Locale::Japanese => "全解除",
            Locale::Chinese => "全部释放",
        }
    }

    pub fn tray_autostart(l: Locale) -> &'static str {
        match l {
            Locale::English => "Start with Windows",
            Locale::Japanese => "Windows起動時に実行",
            Locale::Chinese => "随Windows启动",
        }
    }

    pub fn tray_quit(l: Locale) -> &'static str {
        match l {
            Locale::English => "Quit",
            Locale::Japanese => "終了",
            Locale::Chinese => "退出",
        }
    }

    pub fn tray_tooltip_active(l: Locale) -> &'static str {
        match l {
            Locale::English => "V-Cache Active:",
            Locale::Japanese => "V-Cache適用中:",
            Locale::Chinese => "V-Cache已启用:",
        }
    }

    pub fn tray_tooltip_idle(l: Locale) -> &'static str {
        match l {
            Locale::English => "vcache-controller - Idle",
            Locale::Japanese => "vcache-controller - 待機中",
            Locale::Chinese => "vcache-controller - 空闲",
        }
    }
}
