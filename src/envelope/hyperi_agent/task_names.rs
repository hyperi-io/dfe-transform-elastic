// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The task names of the providers whose tasks we know, as Windows renders them in English.
//!
//! Some hosts give an event the text of another event's task, and its numbers are still right.

/// Sysmon's names by event id, from 1.
const SYSMON: [&str; 26] = [
    "Process Create (rule: ProcessCreate)",
    "File creation time changed (rule: FileCreateTime)",
    "Network connection detected (rule: NetworkConnect)",
    "Sysmon service state changed",
    "Process terminated (rule: ProcessTerminate)",
    "Driver loaded (rule: DriverLoad)",
    "Image loaded (rule: ImageLoad)",
    "CreateRemoteThread detected (rule: CreateRemoteThread)",
    "RawAccessRead detected (rule: RawAccessRead)",
    "Process accessed (rule: ProcessAccess)",
    "File created (rule: FileCreate)",
    "Registry object added or deleted (rule: RegistryEvent)",
    "Registry value set (rule: RegistryEvent)",
    "Registry object renamed (rule: RegistryEvent)",
    "File stream created (rule: FileCreateStreamHash)",
    "Sysmon config state changed",
    "Pipe Created (rule: PipeEvent)",
    "Pipe Connected (rule: PipeEvent)",
    "WmiEventFilter activity detected (rule: WmiEvent)",
    "WmiEventConsumer activity detected (rule: WmiEvent)",
    "WmiEventConsumerToFilter activity detected (rule: WmiEvent)",
    "Dns query (rule: DnsQuery)",
    "File Delete archived (rule: FileDelete)",
    "Clipboard changed (rule: ClipboardChange)",
    "Process Tampering (rule: ProcessTampering)",
    "File Delete logged (rule: FileDeleteDetected)",
];

/// The audit subcategories. A task's high byte, from 0x30, is the category and its low byte the
/// subcategory.
const AUDIT: [&[&str]; 9] = [
    &[
        "Security State Change",
        "Security System Extension",
        "System Integrity",
        "IPsec Driver",
        "Other System Events",
    ],
    &[
        "Logon",
        "Logoff",
        "Account Lockout",
        "IPsec Main Mode",
        "Special Logon",
        "IPsec Quick Mode",
        "IPsec Extended Mode",
        "Other Logon/Logoff Events",
        "Network Policy Server",
        "User / Device Claims",
        "Group Membership",
    ],
    &[
        "File System",
        "Registry",
        "Kernel Object",
        "SAM",
        "Other Object Access Events",
        "Certification Services",
        "Application Generated",
        "Handle Manipulation",
        "File Share",
        "Filtering Platform Packet Drop",
        "Filtering Platform Connection",
        "Detailed File Share",
        "Removable Storage",
        "Central Policy Staging",
    ],
    &[
        "Sensitive Privilege Use",
        "Non Sensitive Privilege Use",
        "Other Privilege Use Events",
    ],
    &[
        "Process Creation",
        "Process Termination",
        "DPAPI Activity",
        "RPC Events",
        "Plug and Play Events",
        "Token Right Adjusted Events",
    ],
    &[
        "Audit Policy Change",
        "Authentication Policy Change",
        "Authorization Policy Change",
        "MPSSVC Rule-Level Policy Change",
        "Filtering Platform Policy Change",
        "Other Policy Change Events",
    ],
    &[
        "User Account Management",
        "Computer Account Management",
        "Security Group Management",
        "Distribution Group Management",
        "Application Group Management",
        "Other Account Management Events",
    ],
    &[
        "Directory Service Access",
        "Directory Service Changes",
        "Directory Service Replication",
        "Detailed Directory Service Replication",
    ],
    &[
        "Credential Validation",
        "Kerberos Service Ticket Operations",
        "Other Account Logon Events",
        "Kerberos Authentication Service",
    ],
];

/// The task of a Security event that always has the same one, for a shipper that sends no number.
fn audit_task(event_id: u64) -> Option<u64> {
    Some(match event_id {
        4697 => 0x3001,
        4624 | 4648 => 0x3100,
        4634 | 4647 => 0x3101,
        4672 => 0x3104,
        4627 => 0x310A,
        4698 | 4699 | 4702 => 0x3204,
        5140 | 5142 => 0x3208,
        5145 => 0x320B,
        4688 | 4696 => 0x3400,
        4689 => 0x3401,
        4720 | 4722 | 4724 | 4726 | 4738 => 0x3600,
        4728 | 4729 | 4732 | 4735 => 0x3602,
        4776 => 0x3800,
        4769 | 4770 => 0x3801,
        4768 => 0x3803,
        _ => return None,
    })
}

/// The name of an opcode of `provider`'s own, by its number.
pub(super) fn opcode_name(provider: &str, opcode: u64) -> Option<&'static str> {
    (provider == "Microsoft-Windows-PowerShell" && opcode == 15).then_some("On create calls")
}

/// The name of `provider`'s task, by its number or, for Sysmon, by the event's id.
pub(super) fn task_name(
    provider: &str,
    event_id: Option<u64>,
    task: Option<u64>,
) -> Option<&'static str> {
    match provider {
        "Microsoft-Windows-Sysmon" => {
            let at = usize::try_from(event_id?.checked_sub(1)?).ok()?;
            SYSMON.get(at).copied()
        }
        "Microsoft-Windows-Security-Auditing" => {
            let task = task.or_else(|| audit_task(event_id?))?;
            let task = usize::try_from(task).ok()?;
            let category = AUDIT.get((task >> 8).checked_sub(0x30)?)?;
            category.get(task & 0xFF).copied()
        }
        "Microsoft-Windows-PowerShell" => match task? {
            2 => Some("Execute a Remote Command"),
            4 => Some("PowerShell Console Startup"),
            102 => Some("Starting Command"),
            103 => Some("Stopping Command"),
            106 => Some("Executing Pipeline"),
            111 => Some("PowerShell Named Pipe IPC"),
            _ => None,
        },
        _ => None,
    }
}

/// Whether `text` is the name of one of `provider`'s tasks.
pub(super) fn is_task(provider: &str, text: &str) -> bool {
    match provider {
        "Microsoft-Windows-Sysmon" => SYSMON.contains(&text),
        "Microsoft-Windows-Security-Auditing" => AUDIT.iter().any(|names| names.contains(&text)),
        _ => (0..=111).any(|task| task_name(provider, None, Some(task)) == Some(text)),
    }
}
