// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Hand-written runners, keyed by the script each stands in for.
//!
//! The ladder recognises a script's TEXT and dispatches to a runner written
//! for that pattern. A script that appears in only one pipeline costs a whole
//! matcher and pays back one event, and a matcher gated on a keyword can claim
//! a script it cannot run. For those the script's behaviour is written as one
//! function local to its source and registered here against the hash of the
//! script's text. [`crate::plan::PainlessPlan`] consults this table before
//! the params matcher and the ladder, once per call site, so a registered
//! script bypasses whatever claimed it and the hot path pays nothing.
//!
//! One module per source, one `fn` per script, every entry in that module's
//! `ENTRIES`. A function is promoted to a pattern the day a second source
//! spells the same script.
//!
//! The key is [`script_hash`]. `crates/dfe-transforms/tests/bespoke_registry.rs`
//! holds every registered hash to a script in the generated tree, so a vendor
//! change fails loudly instead of falling back to the ladder in silence.
//!
//! How a script maps onto [`Event`]: `ctx.a.b` reads as `event.get("a.b")`
//! and writes as `event.set`; a path the script reads back after writing goes
//! through `Event::update`, because `set` splits a dotted key that `get`
//! honours flat. `x != null` is `has_value`, `containsKey` is `has`, and a
//! removal is `Event::remove` -- never `Map::remove`, which reorders the
//! document under `preserve_order`. `new HashSet()` iterates in Java bucket
//! order, which `crate::helpers::java_bucket` reproduces. `params.x` is the
//! `params` value handed to the runner. The processor's `if:` guard is not
//! part of the script and stays where the generator put it.

use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

use serde_json::Value;
use sha2::{Digest, Sha256};

use dfe_core::event::Event;

mod abnormal_security;
mod airlock_digital;
mod akamai;
mod amazon_security_lake;
mod anthropic_metrics;
mod apache_spark;
mod arista_ngfw;
mod atlassian_jira;
mod auditd;
mod auditd_manager;
mod auth0;
mod aws;
mod aws_bedrock;
mod aws_bedrock_agentcore;
mod aws_billing;
mod aws_securityhub;
mod axonius;
mod azure_ai_foundry;
mod azure_frontdoor;
mod azure_network_watcher_nsg;
mod azure_network_watcher_vnet;
mod azure_openai;
mod backstage;
mod beelzebub;
mod beyondtrust_epm;
mod bitwarden;
mod box_events;
mod canva;
mod carbon_black_cloud;
mod cato_networks;
mod cef;
mod ceph;
mod checkpoint;
mod cisco_asa;
mod cisco_ftd;
mod cisco_ios;
mod cisco_ise;
mod cisco_meraki;
mod cisco_secure_endpoint;
mod citrix_adc;
mod claroty_ctd;
mod claude_code;
mod cloudflare_logpush;
mod cockroachdb;
mod coredns;
mod couchbase;
mod crowdstrike;
mod cyberark_epm;
mod cyberark_pta;
mod cyberarkpas;
mod cybereason;
mod cyera;
mod darktrace;
mod dataminr_pulse;
mod doppel;
mod doppler;
mod elastic_agent;
mod elastic_package_registry;
mod elasticsearch;
mod entityanalytics_ad;
mod entityanalytics_entra_id;
mod entityanalytics_okta;
mod eset_protect;
mod ess_billing;
mod extrahop;
mod f5_bigip;
mod falco;
mod fortinet;
mod gcp_vertexai;
mod github;
mod gitlab;
mod google_scc;
mod google_secops;
mod google_workspace;
mod grafana;
mod hackerone;
mod hid_bravura_monitor;
mod iis;
mod imperva;
mod island_browser;
mod jamf_compliance_reporter;
mod jamf_pro;
mod jamf_protect;
mod kafka;
mod kolide;
mod kubernetes;
mod lastpass;
mod line_time_zone;
mod logstash;
mod lyve_cloud;
mod microsoft_defender_cloud;
mod microsoft_exchange_online;
mod microsoft_intune;
mod microsoft_sqlserver;
mod modsecurity;
mod mongodb_atlas;
mod mysql;
mod netbox;
mod network_traffic;
mod nginx;
mod nginx_ingress_controller;
mod nozomi_networks;
mod o365;
mod okta;
mod openai;
mod oracle_weblogic;
mod osquery_manager;
mod panw;
mod panw_cortex_xdr;
mod postgresql;
mod prisma_access;
mod prisma_cloud;
mod proofpoint_365totalprotection;
mod proofpoint_essentials;
mod proofpoint_tap;
mod qualys_vmdr;
mod rubrik;
mod salesforce;
mod sentinel_one_cloud_funnel;
mod servicenow;
mod slack;
mod snyk;
mod splunk;
mod squid;
mod statsd;
mod stormshield;
mod sublime_security;
mod suricata;
mod swimlane;
mod symantec_endpoint_security;
mod sysdig;
mod sysmon_linux;
mod system;
mod tanium;
mod teleport;
mod tenable_io;
mod tenable_ot_security;
mod tenable_sc;
mod thycotic_ss;
mod ti_anomali;
mod ti_crowdstrike;
mod ti_custom;
mod ti_eset;
mod ti_mandiant_advantage;
mod ti_misp;
mod ti_opencti;
mod ti_otx;
mod ti_rapid7_threat_command;
mod ti_recordedfuture;
mod ti_socradar_feeds;
mod ti_socradar_taxii;
mod ti_threatconnect;
mod ti_threatq;
mod ti_ticura;
mod traefik;
mod trend_micro_vision_one;
mod trendmicro;
mod tychon;
mod vsphere;
mod wiz;
mod xm_cyber;
mod zoom;
mod zscaler_zia;
mod zscaler_zpa;

/// A script equivalent's effect on one event.
///
/// `params` is the pipeline's `params` block verbatim, [`Value::Null`] when
/// the processor carries none.
pub type Runner = fn(&mut Event, &Value);

/// One hand-written script equivalent.
pub struct Entry {
    /// [`script_hash`] of the script this stands in for.
    pub hash: &'static str,
    /// The source the runner lives under.
    pub source: &'static str,
    /// The function's name.
    pub name: &'static str,
    /// The runner.
    pub run: Runner,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bespoke({}::{})", self.source, self.name)
    }
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
    }
}

impl Eq for Entry {}

/// Every source module's entries, in registration order.
const ENTRIES: &[&[Entry]] = &[
    abnormal_security::ENTRIES,
    airlock_digital::ENTRIES,
    akamai::ENTRIES,
    amazon_security_lake::ENTRIES,
    anthropic_metrics::ENTRIES,
    apache_spark::ENTRIES,
    arista_ngfw::ENTRIES,
    atlassian_jira::ENTRIES,
    auditd::ENTRIES,
    auditd_manager::ENTRIES,
    auth0::ENTRIES,
    aws::ENTRIES,
    aws_bedrock::ENTRIES,
    aws_bedrock_agentcore::ENTRIES,
    aws_billing::ENTRIES,
    aws_securityhub::ENTRIES,
    axonius::ENTRIES,
    azure_ai_foundry::ENTRIES,
    azure_frontdoor::ENTRIES,
    azure_network_watcher_nsg::ENTRIES,
    azure_network_watcher_vnet::ENTRIES,
    azure_openai::ENTRIES,
    backstage::ENTRIES,
    beelzebub::ENTRIES,
    beyondtrust_epm::ENTRIES,
    bitwarden::ENTRIES,
    box_events::ENTRIES,
    canva::ENTRIES,
    carbon_black_cloud::ENTRIES,
    cato_networks::ENTRIES,
    cef::ENTRIES,
    ceph::ENTRIES,
    checkpoint::ENTRIES,
    cisco_asa::ENTRIES,
    cisco_ftd::ENTRIES,
    cisco_ios::ENTRIES,
    cisco_ise::ENTRIES,
    cisco_meraki::ENTRIES,
    cisco_secure_endpoint::ENTRIES,
    citrix_adc::ENTRIES,
    claroty_ctd::ENTRIES,
    claude_code::ENTRIES,
    cloudflare_logpush::ENTRIES,
    cockroachdb::ENTRIES,
    coredns::ENTRIES,
    couchbase::ENTRIES,
    crowdstrike::ENTRIES,
    cyberark_epm::ENTRIES,
    cyberark_pta::ENTRIES,
    cyberarkpas::ENTRIES,
    cybereason::ENTRIES,
    cyera::ENTRIES,
    darktrace::ENTRIES,
    dataminr_pulse::ENTRIES,
    doppel::ENTRIES,
    doppler::ENTRIES,
    elastic_agent::ENTRIES,
    elastic_package_registry::ENTRIES,
    elasticsearch::ENTRIES,
    entityanalytics_ad::ENTRIES,
    entityanalytics_entra_id::ENTRIES,
    entityanalytics_okta::ENTRIES,
    eset_protect::ENTRIES,
    ess_billing::ENTRIES,
    extrahop::ENTRIES,
    f5_bigip::ENTRIES,
    falco::ENTRIES,
    fortinet::ENTRIES,
    gcp_vertexai::ENTRIES,
    github::ENTRIES,
    gitlab::ENTRIES,
    google_scc::ENTRIES,
    google_secops::ENTRIES,
    google_workspace::ENTRIES,
    grafana::ENTRIES,
    hackerone::ENTRIES,
    hid_bravura_monitor::ENTRIES,
    iis::ENTRIES,
    imperva::ENTRIES,
    island_browser::ENTRIES,
    jamf_compliance_reporter::ENTRIES,
    jamf_pro::ENTRIES,
    jamf_protect::ENTRIES,
    kafka::ENTRIES,
    kolide::ENTRIES,
    kubernetes::ENTRIES,
    lastpass::ENTRIES,
    line_time_zone::ENTRIES,
    logstash::ENTRIES,
    lyve_cloud::ENTRIES,
    microsoft_defender_cloud::ENTRIES,
    microsoft_exchange_online::ENTRIES,
    microsoft_intune::ENTRIES,
    microsoft_sqlserver::ENTRIES,
    modsecurity::ENTRIES,
    mongodb_atlas::ENTRIES,
    mysql::ENTRIES,
    netbox::ENTRIES,
    network_traffic::ENTRIES,
    nginx::ENTRIES,
    nginx_ingress_controller::ENTRIES,
    nozomi_networks::ENTRIES,
    o365::ENTRIES,
    okta::ENTRIES,
    openai::ENTRIES,
    oracle_weblogic::ENTRIES,
    osquery_manager::ENTRIES,
    panw::ENTRIES,
    panw_cortex_xdr::ENTRIES,
    postgresql::ENTRIES,
    prisma_access::ENTRIES,
    prisma_cloud::ENTRIES,
    proofpoint_365totalprotection::ENTRIES,
    proofpoint_essentials::ENTRIES,
    proofpoint_tap::ENTRIES,
    qualys_vmdr::ENTRIES,
    rubrik::ENTRIES,
    salesforce::ENTRIES,
    sentinel_one_cloud_funnel::ENTRIES,
    servicenow::ENTRIES,
    slack::ENTRIES,
    snyk::ENTRIES,
    splunk::ENTRIES,
    squid::ENTRIES,
    statsd::ENTRIES,
    stormshield::ENTRIES,
    sublime_security::ENTRIES,
    suricata::ENTRIES,
    swimlane::ENTRIES,
    symantec_endpoint_security::ENTRIES,
    sysdig::ENTRIES,
    sysmon_linux::ENTRIES,
    system::ENTRIES,
    tanium::ENTRIES,
    teleport::ENTRIES,
    tenable_io::ENTRIES,
    tenable_ot_security::ENTRIES,
    tenable_sc::ENTRIES,
    thycotic_ss::ENTRIES,
    ti_anomali::ENTRIES,
    ti_crowdstrike::ENTRIES,
    ti_custom::ENTRIES,
    ti_eset::ENTRIES,
    ti_mandiant_advantage::ENTRIES,
    ti_misp::ENTRIES,
    ti_opencti::ENTRIES,
    ti_otx::ENTRIES,
    ti_rapid7_threat_command::ENTRIES,
    ti_recordedfuture::ENTRIES,
    ti_socradar_feeds::ENTRIES,
    ti_socradar_taxii::ENTRIES,
    ti_threatconnect::ENTRIES,
    ti_threatq::ENTRIES,
    ti_ticura::ENTRIES,
    traefik::ENTRIES,
    trend_micro_vision_one::ENTRIES,
    trendmicro::ENTRIES,
    tychon::ENTRIES,
    vsphere::ENTRIES,
    wiz::ENTRIES,
    xm_cyber::ENTRIES,
    zoom::ENTRIES,
    zscaler_zia::ENTRIES,
    zscaler_zpa::ENTRIES,
];

/// The key a script is registered under.
///
/// The script with its escapes resolved, its `//` and `/* */` comments
/// removed outside string literals, every run of whitespace collapsed to one
/// space and both ends trimmed, hashed with SHA-256 and rendered as lowercase
/// hex. Whitespace and comments are normalised so the YAML source, the
/// generated plan and a hand-pasted copy all key the same.
#[must_use]
pub fn script_hash(script: &str) -> String {
    let mut hasher = Sha256::new();
    let mut started = false;
    let mut pending_space = false;
    let mut buf = [0u8; 4];
    for ch in without_comments(script).chars() {
        if ch.is_whitespace() {
            pending_space = started;
            continue;
        }
        if pending_space {
            hasher.update(b" ");
            pending_space = false;
        }
        hasher.update(ch.encode_utf8(&mut buf).as_bytes());
        started = true;
    }
    lower_hex(&hasher.finalize())
}

/// The script with its comments replaced by a space, string literals kept whole.
fn without_comments(script: &str) -> String {
    let mut out = String::with_capacity(script.len());
    let mut chars = script.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(ch) = chars.next() {
        if let Some(q) = quote {
            out.push(ch);
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match (ch, chars.peek()) {
            ('\'' | '"', _) => {
                quote = Some(ch);
                out.push(ch);
            }
            ('/', Some('/')) => {
                for skipped in chars.by_ref() {
                    if skipped == '\n' {
                        break;
                    }
                }
                out.push(' ');
            }
            ('/', Some('*')) => {
                chars.next();
                let mut last = '\0';
                for skipped in chars.by_ref() {
                    if last == '*' && skipped == '/' {
                        break;
                    }
                    last = skipped;
                }
                out.push(' ');
            }
            _ => out.push(ch),
        }
    }
    out
}

/// A digest as lower-case hex, the form Painless's `sha1()` and `sha256()` return.
pub(crate) fn lower_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

/// The runner registered for a script, if any.
#[must_use]
pub fn lookup(script: &str) -> Option<&'static Entry> {
    table().get(script_hash(script).as_str()).copied()
}

/// The runner registered under a script hash, if any.
#[must_use]
pub fn lookup_hash(hash: &str) -> Option<&'static Entry> {
    table().get(hash).copied()
}

/// Every registered runner.
pub fn entries() -> impl Iterator<Item = &'static Entry> {
    ENTRIES.iter().flat_map(|module| module.iter())
}

fn table() -> &'static HashMap<&'static str, &'static Entry> {
    static TABLE: OnceLock<HashMap<&'static str, &'static Entry>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut map = HashMap::new();
        for entry in entries() {
            assert!(
                map.insert(entry.hash, entry).is_none(),
                "two bespoke runners are registered under {}",
                entry.hash
            );
        }
        map
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_ignores_whitespace_layout_but_not_content() {
        let one = script_hash("ctx.a = 1;\n  ctx.b = 2;  ");
        assert_eq!(one, script_hash("ctx.a = 1; ctx.b = 2;"));
        assert_eq!(one.len(), 64);
        assert_ne!(one, script_hash("ctx.a = 1;ctx.b = 2;"));
        assert_ne!(one, script_hash("ctx.a = 1; ctx.b = 3;"));
    }

    #[test]
    fn unregistered_script_has_no_entry() {
        assert!(lookup("def nothing() { return 1; }").is_none());
    }
}
