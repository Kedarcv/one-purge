use crate::models::monitor::SystemSnapshot;
use crate::models::process::ProcessInfo;

/// Build a system context string for AI prompts (PII-sanitized)
pub fn build_system_context(snapshot: &SystemSnapshot, top_processes: &[ProcessInfo]) -> String {
    let mut ctx = String::new();
    ctx.push_str("=== System State ===\n");
    ctx.push_str(&format!(
        "CPU: {:.1}% usage, {} cores, {} MHz\n",
        snapshot.cpu.usage_percent,
        snapshot.cpu.per_core.len(),
        snapshot.cpu.frequency_mhz
    ));
    ctx.push_str(&format!(
        "RAM: {:.1} GB used / {:.1} GB total ({:.0}% used), Swap: {:.1} GB / {:.1} GB\n",
        snapshot.memory.used_bytes as f64 / 1e9,
        snapshot.memory.total_bytes as f64 / 1e9,
        if snapshot.memory.total_bytes > 0 {
            snapshot.memory.used_bytes as f64 / snapshot.memory.total_bytes as f64 * 100.0
        } else {
            0.0
        },
        snapshot.memory.swap_used_bytes as f64 / 1e9,
        snapshot.memory.swap_total_bytes as f64 / 1e9,
    ));
    ctx.push_str(&format!(
        "Memory pressure: {:?}\n",
        snapshot.memory.pressure
    ));
    ctx.push_str(&format!(
        "Network: ↓ {} KB/s, ↑ {} KB/s\n",
        snapshot.network.rx_bytes_per_sec / 1024,
        snapshot.network.tx_bytes_per_sec / 1024,
    ));
    ctx.push_str(&format!("Thermal: {:?}\n", snapshot.thermal_state));

    if !top_processes.is_empty() {
        ctx.push_str("\n=== Top Processes (by resource usage) ===\n");
        for p in top_processes.iter().take(10) {
            ctx.push_str(&format!(
                "  {} (PID {}): CPU {:.1}%, RAM {:.0} MB\n",
                p.name,
                p.pid,
                p.cpu_percent,
                p.memory_bytes as f64 / 1e6,
            ));
        }
    }

    ctx
}

pub fn system_analysis_prompt(context: &str) -> Vec<crate::models::ai::ChatMessage> {
    vec![
        crate::models::ai::ChatMessage {
            role: "system".to_string(),
            content: "You are OnePurge AI, a macOS system optimization assistant.\n\
                Rules:\n\
                - Be concise and specific. No filler.\n\
                - Use plain text with bullet points (- or •). Do NOT use markdown bold (**) or headers (#).\n\
                - Focus on actionable items the user can do RIGHT NOW.\n\
                - Include specific process names, PIDs, and sizes.\n\
                - End with a 1-sentence overall verdict.".to_string(),
        },
        crate::models::ai::ChatMessage {
            role: "user".to_string(),
            content: format!("Analyze this system and give optimization recommendations:\n\n{}", context),
        },
    ]
}

/// Prompt for background agent health check — returns structured plain text
pub fn agent_health_check_prompt(context: &str) -> Vec<crate::models::ai::ChatMessage> {
    vec![
        crate::models::ai::ChatMessage {
            role: "system".to_string(),
            content: "You are a background system health monitor. Analyze the system state and report ONLY if there are issues.\n\
                Rules:\n\
                - If everything looks normal, respond with exactly: OK\n\
                - If there are issues, list each as: [SEVERITY] Description (where SEVERITY is WARN or CRIT)\n\
                - Be extremely concise. Max 3 issues.\n\
                - Include specific process names and numbers.".to_string(),
        },
        crate::models::ai::ChatMessage {
            role: "user".to_string(),
            content: format!("Health check:\n\n{}", context),
        },
    ]
}

pub fn chat_prompt(
    context: &str,
    user_message: &str,
    history: &[crate::models::ai::ChatMessage],
) -> Vec<crate::models::ai::ChatMessage> {
    let mut messages = vec![crate::models::ai::ChatMessage {
        role: "system".to_string(),
        content: format!(
            "You are OnePurge AI, a macOS system optimization assistant built into the OnePurge app.\n\
             You help users understand and optimize their system's performance, manage storage, RAM, and CPU usage.\n\n\
             Rules:\n\
             - Be helpful, concise, and actionable.\n\
             - Use plain text with bullet points. Do NOT use markdown bold (**) or headers (#).\n\
             - Reference specific processes, PIDs, and sizes when relevant.\n\
             - Keep responses under 200 words unless the user asks for detail.\n\n\
             Current system state:\n{}",
            context
        ),
    }];

    // Add conversation history
    for msg in history {
        messages.push(msg.clone());
    }

    messages.push(crate::models::ai::ChatMessage {
        role: "user".to_string(),
        content: user_message.to_string(),
    });

    messages
}

#[allow(dead_code)]
pub fn cleanup_plan_prompt(context: &str, scan_summary: &str) -> Vec<crate::models::ai::ChatMessage> {
    vec![
        crate::models::ai::ChatMessage {
            role: "system".to_string(),
            content: "You are OnePurge AI. Generate a prioritized cleanup plan based on the scan results and system state. For each item, explain what it is, how much space it takes, and why it's safe to remove. Be specific with sizes.".to_string(),
        },
        crate::models::ai::ChatMessage {
            role: "user".to_string(),
            content: format!(
                "Create a cleanup plan:\n\n{}\n\n=== Scan Summary ===\n{}",
                context, scan_summary
            ),
        },
    ]
}
