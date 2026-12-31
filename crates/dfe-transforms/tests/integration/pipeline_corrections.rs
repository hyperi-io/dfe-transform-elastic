// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Fields whose upstream step is wrong, and the value each must hold here.

use dfe_runtime::Transform;
use dfe_transforms::filebeat::{
    amazon_security_lake_event, auditd_log, aws_cloudtrail, box_events_events, cisco_ftd,
    cisco_secure_email_gateway_log, coredns_log, elasticsearch_slowlog, f5_bigip_log, falco_alerts,
    fortinet, fortinet_fortimanager_log, gcp_audit, jamf_protect_telemetry, juniper_srx_log,
    m365_defender_event, microsoft_dhcp_log, netskope_alerts_events_v2, okta, panw, pfsense_log,
    rapid7_insightvm_asset_vulnerability, sentinel_one_cloud_funnel_event, sophos_xg,
    sysmon_linux_log, teleport_audit, ti_cif3_feed, ti_crowdstrike_ioc, ti_opencti_indicator,
    ti_socradar_taxii_indicator, traefik_access, windows_forwarded, windows_powershell_operational,
    windows_sysmon_operational, wiz_defend, zeronetworks_audit, zscaler_zia_tunnel,
};
use serde_json::{Value, json};

use crate::script_effects::check;

/// A record the pipeline reads out of `message`.
fn sent(record: Value) -> Value {
    json!({ "message": record.to_string() })
}

/// Each source's record, where its value belongs and the value.
#[test]
fn a_value_lands_where_the_source_means_it() {
    let waf = |reason: &str| {
        json!({ "message": format!(
            "<30>log_type=\"WAF\" reason=\"{reason}\" httpstatus=\"404\" bytessent=\"42\""
        ) })
    };
    let jamf = |event: Value| json!({ "json": { "event": event } });
    let login = |app: Value| {
        let instigator = json!({ "audit_token": { "e_username": "root" } });
        jamf(json!({ "btm_launch_item_add": { "app": app, "instigator": instigator } }))
    };
    let app = json!({ "audit_token": { "e_username": "alice" } });
    let token = |tty: Value| {
        jamf(json!({ "authentication": { "data": { "token": { "instigator": { "tty": tty } } } } }))
    };
    let mut okta_debug =
        sent(json!({ "debugContext": { "debugData": { "grantType": "password" } } }));
    okta_debug["_conf"] = json!({ "remove_flattened_debug": true });
    let session = |directory: Value| {
        sent(json!({ "event": "session.network", "action": 1, "working_directory": directory }))
    };
    let proof = "Vulnerable software installed: Example JRE 17.1";
    let vulnerable = sent(json!({
        "os_family": "Mac OS X",
        "vulnerability": { "proof": proof, "key": "/opt/example/lib.jar" },
    }));
    let responsible = json!({ "json": {
        "event": { "chroot": {} },
        "process": {
            "parent_audit_token": { "e_username": "root" },
            "responsible_audit_token": { "e_username": "alice" },
        },
    } });
    let decrypted = json!({
        "message": "1,2026/02/03 04:05:06,0123,DECRYPTION,start,1,2026/02/03 04:05:06,192.0.2.1",
    });
    let service = |dlls: Value| {
        json!({ "entity_type": "Windows-Service", "observable_value": "example",
                "serviceDlls": { "edges": dlls } })
    };
    let observed = json!({
        "id": "0", "created": "2026-01-01T00:00:00Z", "modified": "2026-01-01T00:00:00Z",
        "standard_id": "indicator--0", "is_inferred": false, "revoked": false,
        "confidence": 50, "lang": "en", "pattern_type": "stix", "pattern": "[]",
        "name": "example", "description": "example", "valid_from": "2026-01-01T00:00:00Z",
        "valid_until": "2027-01-01T00:00:00Z", "x_opencti_score": 50,
        "x_opencti_detection": false, "x_opencti_main_observable_type": "Windows-Service",
        "objectMarking": [], "objectLabel": [], "killChainPhases": [],
        "externalReferences": { "edges": [] },
        "observables": { "edges": [
            { "node": service(json!([{ "node": { "name": "a.dll" } }])) },
        ] },
    });
    let mut indicator = sent(json!({ "modified_on": "2026-01-01T00:00:00Z" }));
    indicator["_conf"] = json!({ "ioc_expiration_duration": "2d" });
    let amber = "marking-definition--f88d31f6-486f-44da-b317-01333bde0b82";
    let sysmon = |id: &str| {
        json!({ "winlog": {
            "channel": "Microsoft-Windows-Sysmon/Operational",
            "event_id": id,
            "event_data": { "Hashes": "SHA1=0123456789ABCDEF0123456789ABCDEF01234567" },
        } })
    };
    let sha1 = "0123456789abcdef0123456789abcdef01234567";
    let failed_login = sent(json!({
        "eventSource": "signin.amazonaws.com",
        "eventName": "ConsoleLogin",
        "responseElements": { "ConsoleLogin": "Failure" },
    }));
    let forwarded = json!({
        "rule": "Shell in container",
        "priority": "Notice",
        "output_fields": { "fd.cip": "192.0.2.1" },
    });
    let finding =
        |cve: Value| sent(json!({ "category_uid": 2, "vulnerabilities": [{ "cve": cve }] }));
    let (micros, dated) = (1_722_327_712_965_081_i64, "2024-07-30T08:21:52.965Z");
    let lake: &dyn Transform = &amazon_security_lake_event::default::Default;
    let vulnerabilities = "ocsf.vulnerabilities";
    let sophos: &dyn Transform = &sophos_xg::default::Default;
    let jamf_protect: &dyn Transform = &jamf_protect_telemetry::default::Default;
    let status = "http.response.status_code";
    let (action, interactive) = ("teleport.audit.network.action", "process.interactive");
    let expired = "ti_crowdstrike.ioc.deleted_at";
    let shield = sent(json!({
        "event_type": "SHIELD_ALERT",
        "additional_details": { "shield_alert": { "priority": "medium" } },
    }));
    let refused = json!({ "message": "[ERROR] plugin/errors: 5 example.com. A: refused" });
    for (transform, input, path, expected) in [
        (
            &box_events_events::default::Default as &dyn Transform,
            shield,
            "threat.indicator.confidence",
            json!("Medium"),
        ),
        (
            &coredns_log::default::Default,
            refused,
            "dns.response_code",
            json!("REFUSED"),
        ),
        (
            lake,
            finding(json!({
                "created_time": micros, "created_time_dt": micros,
                "modified_time": micros.to_string(), "modified_time_dt": micros,
            })),
            vulnerabilities,
            json!([{ "cve": {
                "created_time": dated, "created_time_dt": dated,
                "modified_time": dated, "modified_time_dt": dated,
            } }]),
        ),
        (
            lake,
            finding(json!({
                "created_time": 100_000_000_000_000_i64,
                "modified_time": 99_999_999_999_999_i64,
            })),
            vulnerabilities,
            json!([{ "cve": {
                "created_time": "1973-03-03T09:46:40.000Z",
                "modified_time": "5138-11-16T09:46:39.999Z",
            } }]),
        ),
        (
            lake,
            finding(json!({
                "created_time": 1_579_132_903_000_i64,
                "modified_time_dt": "2024-07-30T08:21:52.965891Z",
            })),
            vulnerabilities,
            json!([{ "cve": {
                "created_time": "2020-01-16T00:01:43.000Z",
                "modified_time_dt": dated,
            } }]),
        ),
        (
            lake,
            finding(json!({
                "created_time": 1_722_327_712_965_081_000_i64,
                "modified_time": micros * 10,
            })),
            vulnerabilities,
            json!([{ "cve": { "modified_time": "2515-10-14T11:38:49.650Z" } }]),
        ),
        (
            lake,
            sent(
                json!({ "category_uid": 2, "class_uid": 2001, "malware": [{ "cves": [{
                "created_time": micros, "modified_time": micros,
            }] }] }),
            ),
            "ocsf.malware",
            json!([{ "cves": [{ "created_time": dated, "modified_time": dated }] }]),
        ),
        (sophos, waf("-"), "event.action", json!("allowed")),
        (sophos, waf("-"), "event.kind", json!("event")),
        (sophos, waf("Antivirus"), "event.action", json!("denied")),
        (sophos, waf("-"), status, json!(404)),
        (sophos, waf("-"), "destination.bytes", json!(42)),
        (
            jamf_protect,
            login(app),
            "process.user.name",
            json!("alice"),
        ),
        (
            jamf_protect,
            login(Value::Null),
            "process.user.name",
            json!("root"),
        ),
        (
            jamf_protect,
            token(json!({ "path": "/dev/ttys000" })),
            interactive,
            json!(true),
        ),
        (jamf_protect, token(Value::Null), interactive, json!(false)),
        (
            jamf_protect,
            responsible,
            "process.parent.user.name",
            json!("root"),
        ),
        (
            &panw::default::Default,
            decrypted,
            "event.outcome",
            json!("success"),
        ),
        (
            &ti_opencti_indicator::default::Default,
            observed,
            "opencti.observable.windows_service",
            json!({
                "entity_type": "Windows-Service",
                "service_dlls": [{ "name": "a.dll" }],
                "value": "example",
            }),
        ),
        (
            &okta::default::Default,
            okta_debug,
            "okta.debug_context.debug_data.grant_type",
            json!("password"),
        ),
        (
            &teleport_audit::default::Default,
            session(Value::Null),
            action,
            json!("denied"),
        ),
        (
            &teleport_audit::default::Default,
            session(json!("/srv")),
            action,
            Value::Null,
        ),
        (
            &rapid7_insightvm_asset_vulnerability::default::Default,
            vulnerable.clone(),
            "package.version",
            Value::Null,
        ),
        (
            &rapid7_insightvm_asset_vulnerability::default::Default,
            vulnerable,
            "host.os.type",
            json!("macos"),
        ),
        (
            &ti_crowdstrike_ioc::default::Default,
            indicator,
            expired,
            json!("2026-01-03T00:00:00.000Z"),
        ),
        (
            &ti_socradar_taxii_indicator::default::Default,
            sent(json!({
                "type": "indicator",
                "object_marking_refs": ["marking-definition--0", amber],
            })),
            "threat.indicator.marking.tlp",
            json!("AMBER"),
        ),
        (
            &traefik_access::default::Default,
            sent(json!({ "ClientAddr": "[2001:db8::1]:4242" })),
            "source.ip",
            json!("2001:db8::1"),
        ),
        (
            &windows_forwarded::default::Default,
            sysmon("26"),
            "process.hash",
            Value::Null,
        ),
        (
            &windows_forwarded::default::Default,
            sysmon("26"),
            "file.hash.sha1",
            json!(sha1),
        ),
        (
            &windows_forwarded::default::Default,
            sysmon("23"),
            "process.hash",
            Value::Null,
        ),
        (
            &windows_sysmon_operational::default::Default,
            sysmon("23"),
            "file.hash.sha1",
            json!(sha1),
        ),
        (
            &sysmon_linux_log::default::Default,
            sysmon("23"),
            "file.hash.sha1",
            json!(sha1),
        ),
        (
            &windows_sysmon_operational::default::Default,
            sysmon("27"),
            "file.hash.sha1",
            json!(sha1),
        ),
        (
            &zscaler_zia_tunnel::default::Default,
            sent(json!({ "event": { "datetime": "2026-02-03 04:05:06" } })),
            "@timestamp",
            json!("2026-02-03T04:05:06.000Z"),
        ),
        (
            &f5_bigip_log::default::Default,
            sent(json!({
                "telemetryEventCategory": "LTM",
                "event_timestamp": "2026-02-03:04:05.678Z",
            })),
            "@timestamp",
            json!("2026-02-03T04:05:00.678Z"),
        ),
        (
            &aws_cloudtrail::default::Default,
            failed_login,
            "event.outcome",
            json!("failure"),
        ),
        (
            &falco_alerts::default::Default,
            forwarded.clone(),
            "rule.name",
            json!("Shell in container"),
        ),
        (
            &falco_alerts::default::Default,
            forwarded,
            "client.ip",
            json!("192.0.2.1"),
        ),
    ] {
        check(transform, vec![(path, input, path, expected)]);
    }
}

/// Steps whose upstream condition or path is misspelt, and the value each must write.
#[test]
fn a_step_reads_the_field_it_means() {
    let jamf = |event: Value| json!({ "json": { "event": event } });
    let deleted = json!({ "instigator": { "parent_audit_token": { "e_username": "root" } } });
    let firewall = |rest: &str| {
        json!({ "message": format!(
            "<189>date=2026-02-03 time=04:05:06 devname=\"fw\" type=\"utm\" \
             subtype=\"emailfilter\" level=\"notice\" {rest}"
        ) })
    };
    let gateway = |rest: &str| json!({ "message": format!("<166>Mar  7 09:15:02 {rest}") });
    let login = |result: &str| {
        json!({ "message": format!(
            "1,2026/02/03 04:05:06,0123,AUTHENTICATION,auth,1,2026/02/03 04:05:06,vsys1,192.0.2.1,\
             alice,alice,,policy,1,1,vendor,profile,server,text,client,{result},1"
        ) })
    };
    let cloud = |record: Value| sent(record);
    let hash = "0123456789abcdef0123456789abcdef";
    let imphash = sent(json!({
        "indicator": hash, "itype": "md5", "tags": ["imphash"], "count": 1, "confidence": 8.0,
        "firsttime": "2026-01-01T00:00:00.000000Z", "lasttime": "2026-01-01T00:00:00.000000Z",
        "reporttime": "2026-01-01T00:00:00.000000Z", "uuid": "1",
    }));
    let child = cloud(json!({
        "category": "AdvancedHunting-DeviceProcessEvents",
        "properties": { "ActionType": "ProcessCreated", "InitiatingProcessMD5": hash },
    }));
    let audited = |more: (&str, Value)| {
        let mut record = json!({
            "timestamp": 1_767_225_600_000_i64, "isoTimestamp": "2026-01-01T00:00:00.000Z",
            "auditType": 75, "performedBy": { "name": "alice" },
        });
        record[more.0] = more.1;
        sent(record)
    };
    let entities = json!([{ "id": "a", "name": "A" }, { "id": "b", "name": "B" }]);
    let syscall = |name: &str| {
        json!({
            "rule": "r", "priority": "Notice", "output_fields": { "evt.type": name },
        })
    };
    let jamf_protect: &dyn Transform = &jamf_protect_telemetry::default::Default;
    let esa: &dyn Transform = &cisco_secure_email_gateway_log::default::Default;
    let (category, level) = ("cisco_secure_email_gateway.log.category.name", "log.level");
    for (transform, input, path, expected) in [
        (
            &okta::default::Default as &dyn Transform,
            sent(json!({ "authenticationContext": { "interface": "idp" } })),
            "okta.authentication_context.interface",
            json!("idp"),
        ),
        (
            esa,
            gateway("antispam Info: x"),
            category,
            json!("antispam"),
        ),
        (esa, gateway("antispam Info: x"), level, json!("info")),
        (esa, gateway("antispam a case"), category, json!("antispam")),
        (
            esa,
            gateway("antispam mail_logs: Info: x"),
            category,
            json!("mail_logs"),
        ),
        (
            esa,
            gateway("antispam mail_logs: Info: x"),
            "cisco_secure_email_gateway.log.host",
            json!("antispam"),
        ),
        (
            &fortinet::default::Default,
            firewall("cc=\"b@example.com\""),
            "email.cc.address",
            json!(["b@example.com"]),
        ),
        (
            &fortinet::default::Default,
            firewall("sender=\"a@example.com\" scertissuer=\"CA\""),
            "tls.server.issuer",
            json!("CA"),
        ),
        (
            &fortinet_fortimanager_log::default::Default,
            json!({ "message": "<134>date=2026-02-23 time=22:49:29 tz=\"+0500\" device_id=X \
                                log_id=1 type=event subtype=system remote_ip=192.0.2.1" }),
            "related.ip",
            json!(["192.0.2.1"]),
        ),
        (
            &gcp_audit::default::Default,
            cloud(json!({
                "protoPayload": { "@type": "type.googleapis.com/google.cloud.audit.AuditLog" },
                "resource": { "type": "gce_disk", "labels": { "disk_id": "42" } },
            })),
            "target.entity.id",
            json!(["42"]),
        ),
        (
            jamf_protect,
            jamf(json!({ "su": { "to_username": "root", "from_username": "alice" } })),
            "related.user",
            json!(["root", "alice"]),
        ),
        (
            jamf_protect,
            jamf(json!({ "su": { "to_username": "root" } })),
            "process.args_count",
            json!(0),
        ),
        (
            jamf_protect,
            jamf(json!({ "screensharing_attach": { "session_username": "alice" } })),
            "related.user",
            json!(["alice"]),
        ),
        (
            jamf_protect,
            jamf(json!({ "openssh_logout": { "username": "alice" } })),
            "event.type",
            json!(["info", "end"]),
        ),
        (
            jamf_protect,
            jamf(json!({ "od_delete_user": deleted })),
            "event.type",
            json!(["info", "deletion"]),
        ),
        (
            jamf_protect,
            jamf(json!({ "authentication": { "data": { "od": deleted } } })),
            "process.parent.user.name",
            json!("root"),
        ),
        (
            &juniper_srx_log::default::Default,
            json!({ "message": "<122>1 2026-01-01T00:00:00.000Z fw RT_FLOW - \
                RT_FLOW_SESSION_CREATE [junos@2636.1.1.1.2.129 source-address=\"192.0.2.1\"]" }),
            level,
            json!("critical"),
        ),
        (
            &m365_defender_event::default::Default,
            child,
            "related.hash",
            json!([hash]),
        ),
        (
            &netskope_alerts_events_v2::default::Default,
            sent(json!({ "alert": "yes", "srcport": "abc", "timestamp": 1_767_225_600 })),
            "@timestamp",
            json!("2026-01-01T00:00:00.000Z"),
        ),
        (
            &panw::default::Default,
            login("Auth Success"),
            "event.outcome",
            json!("success"),
        ),
        (
            &panw::default::Default,
            login("Login Failed"),
            "event.outcome",
            json!("failure"),
        ),
        (
            &panw::default::Default,
            login("Timeout"),
            "event.outcome",
            json!("unknown"),
        ),
        (
            &pfsense_log::default::Default,
            json!({ "message": "<30>Jul  4 09:39:41 dhcpd[64305]: DHCPACK on 192.0.2.56 to \
                                4c:55:41:a0:fa:99 (laptop-1) via eth0.60" }),
            "related.hosts",
            json!(["laptop-1"]),
        ),
        (
            &teleport_audit::default::Default,
            sent(json!({ "event": "access_list.review", "roles": ["access"] })),
            "teleport.audit.access_list.membership_requirements_changed.roles",
            json!(["access"]),
        ),
        (
            &ti_cif3_feed::default::Default,
            imphash,
            "related.hash",
            json!([hash]),
        ),
        (
            &traefik_access::default::Default,
            sent(json!({ "StartLocal": "2026-02-03T04:05:06Z" })),
            "@timestamp",
            json!("2026-02-03T04:05:06Z"),
        ),
        (
            &wiz_defend::default::Default,
            sent(json!({ "mitreTechniques": ["T1000"] })),
            "wiz.defend.mitreTechniques",
            Value::Null,
        ),
        (
            &zeronetworks_audit::default::Default,
            audited(("destinationEntitiesList", entities)),
            "zeronetworks.audit.destinationEntitiesList.name",
            json!(["A", "B"]),
        ),
        (
            &zeronetworks_audit::default::Default,
            audited(("userRole", json!(1))),
            "related.user",
            json!(["alice"]),
        ),
        (
            &falco_alerts::default::Default,
            syscall("setfsgid"),
            "event.type",
            json!(["change"]),
        ),
        (
            &falco_alerts::default::Default,
            syscall("execve"),
            "event.type",
            json!(["start"]),
        ),
        (
            &falco_alerts::default::Default,
            syscall("not_a_call"),
            "event.type",
            json!(["info"]),
        ),
        (
            &falco_alerts::default::Default,
            json!({ "rule": "r", "priority": "Notice" }),
            "event.type",
            json!(["info"]),
        ),
    ] {
        check(transform, vec![(path, input, path, expected)]);
    }
}

/// What a host's own records say, where the pipeline drops it or leaves it encoded.
#[test]
fn a_host_record_keeps_what_it_says() {
    let audit = |line: &str| json!({ "message": format!("type={line}") });
    let at = "msg=audit(1792627060.962:27084):";
    let execve = |arguments: &str| audit(&format!("EXECVE {at} argc=2 {arguments}"));
    let args = "process.args";
    check(
        &auditd_log::default::Default,
        vec![
            (
                "an encoded argument",
                execve(r#"a0="sh" a1=6964203E2F746D702F782E74787420323E2631"#),
                args,
                json!(["sh", "id >/tmp/x.txt 2>&1"]),
            ),
            (
                "an encoded argument with nothing to encode",
                execve(r#"a0="/bin/sh" a1=74727565"#),
                args,
                json!(["/bin/sh", "true"]),
            ),
            (
                "a quoted argument that spells hex",
                execve(r#"a0="echo" a1="CAFE20""#),
                args,
                json!(["echo", "CAFE20"]),
            ),
            (
                "an argument outside ASCII",
                execve("a0=2F746D702F636166C3A9 a1=FF20"),
                args,
                json!(["/tmp/café", "ÿ "]),
            ),
            (
                "an argument in parts",
                execve(r#"a0="awk" a1_len=12 a1[0]=7B0A a1[1]=207D a2[0]="ab" a2[1]="cd""#),
                args,
                json!(["awk", "{\n }", "abcd"]),
            ),
            (
                "an argument whose head another record has",
                execve(r#"a1[1]=207D a2="x""#),
                args,
                json!(["[... 1 truncated arguments ...]", " }", "x"]),
            ),
            (
                "a system call's registers",
                audit(&format!(
                    "SYSCALL {at} arch=c000003e syscall=59 a0=20 a1=7D"
                )),
                "auditd.log.a0",
                json!("20"),
            ),
            (
                "a process title",
                audit(&format!(
                    "PROCTITLE {at} proctitle=7368002D63002D2D00696400"
                )),
                "auditd.log.proctitle",
                json!("sh -c -- id"),
            ),
            (
                "a path outside ASCII",
                audit(&format!("PATH {at} item=0 name=2F746D702F636166C3A9")),
                "auditd.log.name",
                json!("/tmp/café"),
            ),
            (
                "fields an agent split and decoded",
                json!({ "auditd": { "log": {
                    "record_type": "EXECVE", "a0": "cafe", "a1": "2020", "proctitle": "cafe",
                } } }),
                args,
                json!(["cafe", "2020"]),
            ),
        ],
    );

    let started = |user: &str| {
        json!({ "winlog": {
            "channel": "Linux-Sysmon/Operational", "event_id": "1",
            "event_data": { "User": user, "Image": "/usr/bin/su" },
        } })
    };
    check(
        &sysmon_linux_log::default::Default,
        vec![
            ("a user", started("ubuntu"), "user.name", json!("ubuntu")),
            (
                "a user and domain",
                started("CORP\\alice"),
                "user.name",
                json!("alice"),
            ),
            ("no user", started("-"), "user.name", Value::Null),
        ],
    );

    let context = "Gravité = Informational\n        Nom d’hôte = ConsoleHost\n        \
                   Application hôte = powershell.exe & {Invoke-AllChecks}";
    let payload = "CommandInvocation (Add-Type) : « Add-Type »\nLiaison de paramètre (Add-Type) : \
                   nom = « AssemblyName » ; valeur = « System.Security »";
    let module = |context: &str, payload: &str| {
        json!({ "winlog": {
            "channel": "Microsoft-Windows-PowerShell/Operational", "event_id": "4103",
            "event_data": { "ContextInfo": context, "Payload": payload },
        } })
    };
    let english = module(
        "Severity = Informational\n        Host Name = ConsoleHost",
        "CommandInvocation(Add-Type): \"Add-Type\"",
    );
    let kept = "winlog.event_data.ContextInfo";
    for transform in [
        &windows_forwarded::default::Default as &dyn Transform,
        &windows_powershell_operational::default::Default,
    ] {
        check(
            transform,
            vec![
                ("French", module(context, payload), kept, json!(context)),
                (
                    "French",
                    module(context, payload),
                    "winlog.event_data.Payload",
                    json!(payload),
                ),
                ("English", english.clone(), kept, Value::Null),
                (
                    "English",
                    english.clone(),
                    "winlog.event_data.Payload",
                    Value::Null,
                ),
            ],
        );
    }
}

/// A step that tidies up a field the record never had costs it nothing after that step.
#[test]
fn a_record_without_a_field_the_pipeline_removes_is_read_whole() {
    let tunnel = "%FTD-6-602303: IPSEC: An outbound LAN-to-LAN SA (SPI= 0x1) between \
                  192.0.2.1 and 198.51.100.2 (user= Not Found) has been created.";
    check(
        &cisco_ftd::default::Default,
        vec![
            (
                "the vendor",
                json!({ "message": tunnel }),
                "observer.vendor",
                json!("Cisco"),
            ),
            (
                "no error",
                json!({ "message": tunnel }),
                "error.message",
                Value::Null,
            ),
        ],
    );
    let slow = sent(json!({
        "event.dataset": "elasticsearch.index_search_slowlog",
        "@timestamp": "2026-01-01T00:00:00.000Z",
        "log.level": "WARN",
        "elasticsearch.slowlog.message": "[idx][0]",
        "elasticsearch.slowlog.took_millis": "1",
    }));
    check(
        &elasticsearch_slowlog::default::Default,
        vec![
            (
                "the service",
                slow.clone(),
                "service.type",
                json!("elasticsearch"),
            ),
            ("no error", slow, "error.message", Value::Null),
        ],
    );
    check(
        &microsoft_dhcp_log::default::Default,
        vec![(
            "a date nobody can read",
            json!({
                "log": { "file": { "path": "C:\\Windows\\System32\\dhcp\\DhcpSrvLog-Mon.log" } },
                "message": "10,13/45/26,00:00:00,Assign,192.0.2.10,host1,0123456789AB,,0,6,,,,,,,,,0",
            }),
            "event.kind",
            json!("pipeline_error"),
        )],
    );
}

#[test]
fn a_process_keeps_its_own_signature_user_and_address() {
    let event = |category: &str, fields: Value| {
        let mut record = json!({ "event.category": category });
        for (key, value) in fields.as_object().expect("fields") {
            record[key] = value.clone();
        }
        sent(record)
    };
    let signed = |source: &str, target: Value| {
        let mut fields = json!({
            "src.process.name": "parent",
            "src.process.signedStatus": "signed",
            "src.process.verifiedStatus": source,
            "tgt.process.name": "child",
        });
        fields["tgt.process.signedStatus"] = target;
        event("process", fields)
    };
    let user = |name: &str| event("file", json!({ "src.process.user": name }));
    let (own, parent) = (
        "process.code_signature.exists",
        "process.parent.code_signature.trusted",
    );
    check(
        &sentinel_one_cloud_funnel_event::default::Default,
        vec![
            (
                "an unsigned child",
                signed("verified", json!("unsigned")),
                own,
                json!(false),
            ),
            (
                "its signed parent",
                signed("verified", json!("unsigned")),
                parent,
                json!(true),
            ),
            (
                "a parent nobody verified",
                signed("unverified", json!("signed")),
                parent,
                json!(false),
            ),
            (
                "a child with no status",
                signed("verified", Value::Null),
                own,
                Value::Null,
            ),
            (
                "a user with no domain",
                user("alice"),
                "user.domain",
                Value::Null,
            ),
            (
                "one with a domain",
                user("EXAMPLE\\alice"),
                "user.domain",
                json!("EXAMPLE"),
            ),
            (
                "the source address",
                event("ip", json!({ "src.ip.address": "192.0.2.1" })),
                "related.ip",
                json!(["192.0.2.1"]),
            ),
            (
                "the source address, once",
                event("ip", json!({ "src.ip.address": "192.0.2.1" })),
                "sentinel_one_cloud_funnel.event.src",
                Value::Null,
            ),
            (
                "a named pipe",
                event("named_pipe", json!({})),
                "event.category",
                Value::Null,
            ),
            (
                "one host",
                event(
                    "file",
                    json!({
                        "endpoint.name": "host-1", "endpoint.os": "windows",
                        "endpoint.type": "server",
                    }),
                ),
                "related.hosts",
                json!(["host-1"]),
            ),
            (
                "the user of the process that acted",
                event(
                    "cross_process",
                    json!({ "src.process.user": "alice", "tgt.process.user": "bob" }),
                ),
                "process.user.name",
                json!("alice"),
            ),
        ],
    );
}
