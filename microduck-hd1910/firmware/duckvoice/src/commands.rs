//! 语音动作口令的确定性解析。
//!
//! 规则移植自 duck-echo 的 `voice_commands.py`（Apache-2.0）：
//! `microduck-replica/software/duck-echo/voice_commands.py` 的 EXACT 表与
//! 否定/引用/顺序词过滤。云端 ASR 不返回置信度，因此这里比 Vosk 更严格：
//! 只做整句精确匹配，不做模糊包含；任何一段认不出，整句都不执行。

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Forward,
    Back,
    Left,
    Right,
    TurnLeft,
    TurnRight,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeadMove {
    Nod,
    Shake,
    Tilt,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Walk {
        direction: Direction,
        continuous: bool,
    },
    Stop,
    Sit,
    Stand,
    /// `robot.do {skill}`：前滚翻、捡东西、踢球、蹲、原地踏步等。
    Skill(&'static str),
    /// `robot.head` 通知序列，结束必回正。
    Head(HeadMove),
    /// `robot.sound {tag}`：不动关节，卸力时也能叫。
    Sound(&'static str),
    /// `robot.action {action}`：v42 预设手势。
    Gesture(&'static str),
}

const NEGATIVE_WORDS: [&str; 4] = ["不", "别", "甭", "勿"];
const SEQUENCE_WORDS: [&str; 4] = ["再", "然后", "接着", "之后"];
const QUOTED_PREFIXES: [&str; 5] = ["复读", "他说", "她说", "我说", "你说"];
const ADDRESSES: [&str; 3] = ["小鸭子", "鸭子", "鸭鸭"];
const STOP_WORDS: [&str; 14] = [
    "停",
    "停下",
    "停下来",
    "停住",
    "站住",
    "别动",
    "停止",
    "停一下",
    "停一下吧",
    "停步",
    "暂停",
    "不要动",
    "别走了",
    "别走",
];

/// 解析一句话。命中返回单个动作；未命中、否定/引用、或多动作（P0 不排队执行）返回 None。
pub fn parse(text: &str) -> Option<Command> {
    // 引号/问号表示「在转述或提问」，不是命令；必须在去标点之前判断。
    if text
        .chars()
        .any(|c| "?？\"'“”‘’「」『』".contains(c))
    {
        return None;
    }
    let text = normalize(text);
    if text.is_empty() {
        return None;
    }
    // 「别动」本身含否定词，先按停词放行。
    if is_stop_normalized(&text) {
        return Some(Command::Stop);
    }
    if NEGATIVE_WORDS.iter().any(|word| text.contains(word))
        || SEQUENCE_WORDS.iter().any(|word| text.contains(word))
        || text.to_ascii_lowercase().contains("unk")
    {
        return None;
    }

    let mut clauses = split_addresses(&text);
    if clauses.first().map(|clause| clause.is_empty()).unwrap_or(true) {
        clauses.remove(0);
    }
    if clauses.last().map(|clause| clause.is_empty()).unwrap_or(false) {
        clauses.pop();
    }
    if clauses.is_empty() || clauses.iter().any(|clause| clause.is_empty()) {
        return None;
    }

    let mut commands = Vec::new();
    for clause in clauses {
        let command = match_clause(clause)?;
        if commands.last() != Some(&command) {
            commands.push(command);
        }
    }
    if commands.contains(&Command::Stop) {
        return Some(Command::Stop);
    }
    // P0 一次只执行一个动作；多动作直接拒绝，避免顺序与中断语义不清。
    if commands.len() == 1 {
        Some(commands[0])
    } else {
        None
    }
}

/// 整句严格停判定：partial ASR 用，没听全的「停」也要能停。
pub fn is_stop(text: &str) -> bool {
    is_stop_normalized(&normalize(text))
}

fn is_stop_normalized(text: &str) -> bool {
    STOP_WORDS.contains(&text)
}

/// 单轮降级链路命中动作时本地回的一句确认语。
pub fn confirmation(command: Command) -> &'static str {
    match command {
        Command::Walk {
            direction: Direction::Forward,
            continuous: true,
        } => "好，我往前走了",
        Command::Walk {
            direction: Direction::Forward,
            continuous: false,
        } => "好，走一步",
        Command::Walk {
            direction: Direction::Back,
            ..
        } => "好，退一步",
        Command::Walk {
            direction: Direction::Left,
            ..
        } => "好，往左挪一步",
        Command::Walk {
            direction: Direction::Right,
            ..
        } => "好，往右挪一步",
        Command::Walk {
            direction: Direction::TurnLeft,
            ..
        }
        | Command::Walk {
            direction: Direction::TurnRight,
            ..
        } => "好，转一下",
        Command::Stop => "好，停住了",
        Command::Sit => "好，坐下啦",
        Command::Stand => "好，站起来了",
        Command::Head(HeadMove::Nod) => "好，点头",
        Command::Head(HeadMove::Shake) => "好，摇头",
        Command::Head(HeadMove::Tilt) => "好，歪个头",
        Command::Sound("greet") => "你好呀",
        Command::Sound(_) => "嘎",
        Command::Gesture("look_up") => "好，抬头",
        Command::Gesture("look_around") => "好，看看四周",
        Command::Gesture("circle") => "好，转个圈",
        Command::Gesture(_) => "嘎",
        Command::Skill("march") => "好，踏起步来",
        Command::Skill("crouch") => "好，蹲一下",
        Command::Skill("roulade") => "好，翻一个",
        Command::Skill("ground_pick") => "好，去捡",
        Command::Skill("kick_left") => "好，踢左脚",
        Command::Skill("kick_right") => "好，踢右脚",
        Command::Skill(_) => "好",
    }
}

fn normalize(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !"，。！、,.!?？".contains(*c))
        .collect()
}

/// 按称呼切句；称呼可出现在开头或结尾，中间出现时必须夹着口令。
fn split_addresses(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = text;
    loop {
        let found = ADDRESSES
            .iter()
            .filter_map(|address| rest.find(address).map(|index| (index, address.len())))
            .min_by_key(|(index, _)| *index);
        match found {
            Some((index, len)) => {
                parts.push(&rest[..index]);
                rest = &rest[index + len..];
            }
            None => {
                parts.push(rest);
                break;
            }
        }
    }
    parts
}

fn match_clause(clause: &str) -> Option<Command> {
    let clause = clause.strip_prefix('请').unwrap_or(clause);
    let clause = clause.strip_suffix('吧').unwrap_or(clause);
    if QUOTED_PREFIXES.iter().any(|prefix| clause.starts_with(prefix)) {
        return None;
    }
    let chopped = clause.strip_suffix("一下").unwrap_or(clause);
    for candidate in [clause, chopped] {
        let squashed = squash(candidate);
        let trimmed = squashed.strip_prefix('鸭').unwrap_or(&squashed);
        let trimmed = trimmed.strip_prefix('请').unwrap_or(trimmed);
        if let Some(command) = exact(trimmed) {
            return Some(command);
        }
    }
    None
}

/// 把「起立起立起立」压成「起立」。
fn squash(text: &str) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    while chars.len() > 2 {
        let mut shrunk = false;
        for cut in 2..=chars.len() / 2 {
            if chars.len() % cut != 0 {
                continue;
            }
            let unit: Vec<char> = chars[..cut].to_vec();
            let mut repeated = Vec::with_capacity(chars.len());
            for _ in 0..chars.len() / cut {
                repeated.extend_from_slice(&unit);
            }
            if repeated == chars {
                chars = unit;
                shrunk = true;
                break;
            }
        }
        if !shrunk {
            break;
        }
    }
    chars.into_iter().collect()
}

fn exact(text: &str) -> Option<Command> {
    use Command::*;
    use Direction::*;
    let command = match text {
        // 走一步（有界脉冲）
        "走一步" | "走一小步" | "向前一步" | "前进一步" | "往前一步" | "迈一步"
        | "迈一小步" | "向前迈一步" => Walk {
            direction: Forward,
            continuous: false,
        },
        // 连续前进
        "往前走" | "向前走" | "前进" | "往前" | "向前" | "一直往前走" => Walk {
            direction: Forward,
            continuous: true,
        },
        // 后退
        "退一步" | "后退" | "往后退" | "向后退" | "退后" | "退一小步" | "往后走一步" => Walk {
            direction: Back,
            continuous: false,
        },
        // 左右横移
        "向左走一步" | "往左" | "左移" | "向左" | "往左边" | "左平移" | "左横移"
        | "往左走一步" | "向左平移" => Walk {
            direction: Left,
            continuous: false,
        },
        "向右走一步" | "往右" | "右移" | "向右" | "往右边" | "右平移" | "右横移"
        | "往右走一步" | "向右平移" => Walk {
            direction: Right,
            continuous: false,
        },
        // 原地转向
        "左转" | "向左转" | "往左转" | "左转弯" | "往左拐" | "左拐" => Walk {
            direction: TurnLeft,
            continuous: false,
        },
        "右转" | "向右转" | "往右转" | "右转弯" | "往右拐" | "右拐" => Walk {
            direction: TurnRight,
            continuous: false,
        },
        // 停（含带否定词的整句，必须在否定过滤之前命中）
        "停" | "停下" | "停下来" | "停住" | "站住" | "别动" | "停止" | "停一下"
        | "停一下吧" | "停步" | "暂停" | "不要动" | "别走了" | "别走" => Stop,
        // 坐 / 站
        "坐下" | "坐下来" | "坐" | "坐一下" | "请坐" => Sit,
        "站起来" | "站起" | "起立" | "起来" | "站" | "站起身" | "站立" | "站好" => Stand,
        // 头：robot.head 通知
        "点头" | "点点头" | "点一下头" | "点个头" | "点下头" | "点头示意" => Head(HeadMove::Nod),
        "摇头" | "摇摇头" | "摇一下头" | "摇个头" | "摇下头" | "晃头" => {
            Head(HeadMove::Shake)
        }
        "歪头" | "歪歪头" | "歪一下头" | "歪个头" | "歪脑袋" | "偏头" => Head(HeadMove::Tilt),
        // 叫一声 / 打招呼：robot.sound
        "叫一声" | "叫一下" | "叫叫" | "叫唤" | "叫" | "嘎嘎" | "嘎嘎叫" | "啾一声" => {
            Sound("chirp")
        }
        "打招呼" | "打个招呼" | "问好" | "问个好" | "问候一下" | "跟人打招呼" => {
            Sound("greet")
        }
        // 手势：robot.action（v42）
        "抬头" | "抬起头" | "往上看" | "仰头" | "抬头看" => Gesture("look_up"),
        "东张西望" | "四处看看" | "看看周围" | "环顾四周" | "四处张望" | "到处看看" => {
            Gesture("look_around")
        }
        "转个圈" | "转一圈" | "原地转圈" | "绕个圈" | "转圈" => Gesture("circle"),
        "嘎一声" | "嘎一下" | "学鸭叫" | "鸭叫" => Gesture("quack"),
        // 技能：robot.do
        "前滚翻" | "翻跟头" | "翻个跟头" | "打个滚" | "滚一个" | "前翻" | "滚翻" | "翻身"
        | "打滚" | "前空翻" | "翻滚" => Skill("roulade"),
        "低头捡东西" | "捡东西" | "低头捡" | "捡个东西" | "捡一下东西" | "低头" | "捡起来"
        | "捡一下" => Skill("ground_pick"),
        "踢左脚" | "左脚踢" | "踢左腿" | "左踢" | "踢一下左脚" => Skill("kick_left"),
        "踢右脚" | "右脚踢" | "踢右腿" | "右踢" | "踢一下右脚" => Skill("kick_right"),
        "蹲一下" | "深蹲" | "蹲下" | "蹲一蹲" | "下蹲" | "蹲蹲" => Skill("crouch"),
        "原地踏步" | "踏两步" | "踏步" | "踏踏脚" | "原地踏两步" => Skill("march"),
        _ => return None,
    };
    Some(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_are_distinct() {
        assert_eq!(
            parse("走一步"),
            Some(Command::Walk {
                direction: Direction::Forward,
                continuous: false
            })
        );
        assert_eq!(
            parse("往前走"),
            Some(Command::Walk {
                direction: Direction::Forward,
                continuous: true
            })
        );
        assert_ne!(parse("走一步"), parse("往前走"));
    }

    #[test]
    fn directions_and_postures() {
        assert_eq!(
            parse("退一步"),
            Some(Command::Walk {
                direction: Direction::Back,
                continuous: false
            })
        );
        assert_eq!(
            parse("往左"),
            Some(Command::Walk {
                direction: Direction::Left,
                continuous: false
            })
        );
        assert_eq!(
            parse("右转"),
            Some(Command::Walk {
                direction: Direction::TurnRight,
                continuous: false
            })
        );
        assert_eq!(parse("坐下"), Some(Command::Sit));
        assert_eq!(parse("站起来"), Some(Command::Stand));
    }

    #[test]
    fn reserved_skills() {
        assert_eq!(parse("原地踏步"), Some(Command::Skill("march")));
        assert_eq!(parse("深蹲"), Some(Command::Skill("crouch")));
    }

    #[test]
    fn rejects_negation_quotes_and_sequence() {
        assert_eq!(parse("不要走一步"), None);
        assert_eq!(parse("别坐下"), None);
        assert_eq!(parse("他说 站起来"), None);
        assert_eq!(parse("再走一步"), None);
        assert_eq!(parse("「走一步」"), None);
        assert_eq!(parse("走一步？"), None);
        assert_eq!(parse("unk"), None);
    }

    #[test]
    fn stop_wins_and_is_strict() {
        assert_eq!(parse("停"), Some(Command::Stop));
        assert_eq!(parse("别动"), Some(Command::Stop));
        assert_eq!(parse("停下鸭子坐下"), Some(Command::Stop));
        assert!(is_stop("停"));
        assert!(is_stop("停下来。"));
        assert!(!is_stop("不要停"));
        assert!(!is_stop("停一下再走"));
    }

    #[test]
    fn bare_walk_is_not_a_command() {
        assert_eq!(parse("走"), None);
        assert_eq!(parse("动"), None);
        assert_eq!(parse("来"), None);
    }

    #[test]
    fn address_can_delimit_clauses() {
        assert_eq!(parse("小鸭子走一步"), parse("走一步"));
        assert_eq!(parse("走一步鸭子"), parse("走一步"));
        assert_eq!(parse("鸭子"), None);
        assert_eq!(parse("鸭子鸭子走一步"), None);
    }

    #[test]
    fn multiple_distinct_commands_are_rejected() {
        assert_eq!(parse("走一步 坐下"), None);
    }

    #[test]
    fn repeated_word_is_squashed() {
        assert_eq!(parse("起立起立"), Some(Command::Stand));
    }

    #[test]
    fn aliases_map_to_same_command() {
        let step = Command::Walk {
            direction: Direction::Forward,
            continuous: false,
        };
        for text in [
            "走一步",
            "走一小步",
            "向前一步",
            "前进一步",
            "往前一步",
            "迈一步",
            "迈一小步",
            "向前迈一步",
        ] {
            assert_eq!(parse(text), Some(step), "{text}");
        }
        let continuous = Command::Walk {
            direction: Direction::Forward,
            continuous: true,
        };
        for text in ["往前走", "向前走", "前进", "往前", "向前", "一直往前走"] {
            assert_eq!(parse(text), Some(continuous), "{text}");
        }
        let back = Command::Walk {
            direction: Direction::Back,
            continuous: false,
        };
        for text in [
            "退一步",
            "后退",
            "往后退",
            "向后退",
            "退后",
            "退一小步",
            "往后走一步",
        ] {
            assert_eq!(parse(text), Some(back), "{text}");
        }
        let left = Command::Walk {
            direction: Direction::Left,
            continuous: false,
        };
        for text in [
            "向左走一步",
            "往左",
            "左移",
            "向左",
            "往左边",
            "左平移",
            "左横移",
            "往左走一步",
            "向左平移",
        ] {
            assert_eq!(parse(text), Some(left), "{text}");
        }
        let right = Command::Walk {
            direction: Direction::Right,
            continuous: false,
        };
        for text in [
            "向右走一步",
            "往右",
            "右移",
            "向右",
            "往右边",
            "右平移",
            "右横移",
            "往右走一步",
            "向右平移",
        ] {
            assert_eq!(parse(text), Some(right), "{text}");
        }
        for text in ["左转", "向左转", "往左转", "左转弯", "往左拐", "左拐"] {
            assert_eq!(
                parse(text),
                Some(Command::Walk {
                    direction: Direction::TurnLeft,
                    continuous: false
                }),
                "{text}"
            );
        }
        for text in ["右转", "向右转", "往右转", "右转弯", "往右拐", "右拐"] {
            assert_eq!(
                parse(text),
                Some(Command::Walk {
                    direction: Direction::TurnRight,
                    continuous: false
                }),
                "{text}"
            );
        }
    }

    #[test]
    fn stop_aliases_win_before_negation() {
        for text in [
            "停",
            "停下",
            "停下来",
            "停住",
            "站住",
            "别动",
            "停止",
            "停一下",
            "停一下吧",
            "停步",
            "暂停",
            "不要动",
            "别走了",
            "别走",
        ] {
            assert_eq!(parse(text), Some(Command::Stop), "{text}");
            assert!(is_stop(text), "{text}");
        }
    }

    #[test]
    fn head_sound_gesture_and_skills() {
        assert_eq!(parse("点点头"), Some(Command::Head(HeadMove::Nod)));
        assert_eq!(parse("点一下头"), Some(Command::Head(HeadMove::Nod)));
        assert_eq!(parse("摇一下头"), Some(Command::Head(HeadMove::Shake)));
        assert_eq!(parse("晃头"), Some(Command::Head(HeadMove::Shake)));
        assert_eq!(parse("歪脑袋"), Some(Command::Head(HeadMove::Tilt)));
        assert_eq!(parse("偏头"), Some(Command::Head(HeadMove::Tilt)));
        assert_eq!(parse("叫一声"), Some(Command::Sound("chirp")));
        assert_eq!(parse("打个招呼"), Some(Command::Sound("greet")));
        assert_eq!(parse("抬头"), Some(Command::Gesture("look_up")));
        assert_eq!(parse("东张西望"), Some(Command::Gesture("look_around")));
        assert_eq!(parse("转个圈"), Some(Command::Gesture("circle")));
        assert_eq!(parse("嘎一声"), Some(Command::Gesture("quack")));
        assert_eq!(parse("前滚翻"), Some(Command::Skill("roulade")));
        assert_eq!(parse("捡东西"), Some(Command::Skill("ground_pick")));
        assert_eq!(parse("踢左脚"), Some(Command::Skill("kick_left")));
        assert_eq!(parse("踢右脚"), Some(Command::Skill("kick_right")));
    }

    #[test]
    fn confirmations_are_nonempty() {
        for command in [
            Command::Walk {
                direction: Direction::Forward,
                continuous: false,
            },
            Command::Stop,
            Command::Sit,
            Command::Stand,
            Command::Skill("march"),
        ] {
            assert!(!confirmation(command).is_empty());
        }
    }
}
