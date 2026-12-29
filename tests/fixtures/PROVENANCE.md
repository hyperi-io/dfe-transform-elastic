# Where these fixtures come from

Two sets live here, and nothing in either comes from Elastic.

- `unencumbered/` holds log samples from CC0, MIT and Apache-2.0 projects. Its own [PROVENANCE.md](unencumbered/PROVENANCE.md) names each upstream and licence.
- `synthetic/` holds samples written for this repository, one file per log variant. Every value is invented: addresses from the documentation ranges (192.0.2.0/24, 198.51.100.0/24, 203.0.113.0/24), names under example.com, made-up identifiers. Each file follows the layout the product's maker publishes, listed below. They are inputs only, with no expected output beside them.

The Elastic integration samples and the documents Elastic's engine produced for them are kept in the private dfe-transform-elastic-dev repository, which runs the parity tests against them. Never copy them back here: `the_fixture_tree_holds_no_elastic_material` in `crates/dfe-transforms/tests/unencumbered.rs` fails a tree holding anything but these two sets.

## The synthetic set

| Files | Format it follows |
|---|---|
| `synthetic/azure/activitylogs-*.log` | Microsoft Learn, Azure Monitor activity log event schema, the storage account and event hub `records` form |
| `synthetic/azure/auditlogs.log` | Microsoft Learn, Entra ID audit log schema as Azure Monitor streams it, with the Microsoft Graph `directoryAudit` properties |
| `synthetic/azure/signinlogs-*.log` | Microsoft Learn, Entra ID sign-in log schema as Azure Monitor streams it, with the Microsoft Graph `signIn` properties |
| `synthetic/crowdstrike/falcon-*.log` | CrowdStrike Falcon streaming API events as the Falcon SIEM Connector writes them: `metadata` plus `event` |
| `synthetic/okta/system-log.log` | Okta developer docs, System Log API `LogEvent` object |
| `synthetic/fortinet/fortigate*.log` | Fortinet FortiOS Log Reference, 6.2 and 7.4, and the 7.4 Administration Guide "Sample logs by log type" |
| `synthetic/cisco_ios/*.log` | Cisco IOS System Message Guide, message format with and without the syslog header |
| `synthetic/cisco_nexus/nexus.log` | Cisco NX-OS System Message Guide, remote syslog format with the origin id |
| `synthetic/cisco_meraki/*.log` | Cisco Meraki, Syslog Event Types and Log Samples |
| `synthetic/o365/*.log` | Microsoft Learn, Office 365 Management Activity API schema, nested under `o365audit` the way the filebeat o365 input delivers it |
| `synthetic/panw/*.log` | Palo Alto Networks PAN-OS Syslog Field Descriptions, traffic, threat and User-ID log fields in order |
| `synthetic/aws_awshealth/*.log` | [AWS Health events Amazon EventBridge schema](https://docs.aws.amazon.com/health/latest/ug/aws-health-events-eventbridge-schema.html) |
| `synthetic/gcp_vertexai_prompt_response_logs/*.log` | [Vertex AI request-response logging](https://cloud.google.com/vertex-ai/generative-ai/docs/multimodal/request-response-logging), the BigQuery table's columns |
| `synthetic/macos_audit/*.log`, `synthetic/macos_log/*.log` | edge-integration-macos's records, as `src/envelope/macos.rs` reads them |
| `synthetic/openai_*/usage.log` | [OpenAI's API description](https://github.com/openai/openai-openapi) (MIT), one `bucket` of an `/organization/usage/` reply |

## Sources with no sample

117 registered sources have no sample in either set. Each name is `filebeat.<name>.default`.

A set of metrics the collector polls into a document of its own. The pipeline reads no line the product writes.

`airflow_statsd`, `apache_spark_application`, `apache_spark_driver`, `apache_spark_executor`, `apache_spark_node`, `aws_bedrock_agentcore_metrics`, `aws_bedrock_guardrails`, `aws_bedrock_runtime`, `aws_billing`, `aws_cloudwatch_metrics`, `aws_dynamodb`, `aws_kafka_metrics`, `aws_kinesis`, `aws_lambda`, `aws_mq_activemq_metrics`, `aws_mq_rabbitmq_metrics`, `aws_natgateway`, `aws_redshift`, `aws_s3_daily_storage`, `aws_s3_request`, `aws_sqs`, `aws_transitgateway`, `aws_usage`, `aws_vpn`, `azure_application_insights_app_insights`, `azure_functions_metrics`, `azure_metrics_container_registry`, `azure_metrics_database_account`, `azure_metrics_monitor`, `azure_metrics_storage_account`, `cassandra_metrics`, `cockroachdb_status`, `envoyproxy_stats`, `etcd_metrics`, `etcd_self`, `etcd_store`, `gcp_cloudrun_metrics`, `gcp_cloudsql_mysql`, `gcp_cloudsql_postgresql`, `gcp_cloudsql_sqlserver`, `gcp_dataproc`, `gcp_firestore`, `gcp_gke`, `gcp_loadbalancing_metrics`, `gcp_pubsub`, `gcp_redis`, `gcp_storage`, `gcp_vertexai_metrics`, `hashicorp_vault_metrics`, `influxdb_advstatus`, `influxdb_status`, `istio_istiod_metrics`, `istio_proxy_metrics`, `kafka_connect_client`, `kafka_connect_connector`, `kafka_connect_task`, `kafka_connect_worker`, `kafka_consumer`, `kafka_controller`, `kafka_jvm`, `kafka_log_manager`, `kafka_network`, `kafka_producer`, `kafka_raft`, `kafka_replica_manager`, `kafka_topic`, `memcached_stats`, `microsoft_sqlserver_availability_groups`, `microsoft_sqlserver_transaction_log`, `mysql_performance`, `nvidia_gpu_stats`, `oracle_memory`, `oracle_performance`, `oracle_sysmetric`, `oracle_system_statistics`, `oracle_tablespace`, `oracle_weblogic_deployed_application`, `oracle_weblogic_threadpool`, `postgresql_activity`, `prometheus_collector`, `prometheus_query`, `redisenterprise_node`, `redisenterprise_proxy`, `spring_boot_memory`, `spring_boot_threading`, `system_process`.

Elastic's own products and programs make the record, so only Elastic publishes its layout.

`cloud_asset_inventory_asset_inventory`, `cloud_defend_alerts`, `cloud_defend_file`, `cloud_defend_process`, `elasticsearch_ingest_pipeline`, `ess_billing_credits`, `logstash_pipeline`, `logstash_plugins`, `osquery_manager_action_responses`, `osquery_manager_query_profile`.

Packetbeat builds the record from captured packets, so the product writes no line.

`network_traffic_amqp`, `network_traffic_cassandra`, `network_traffic_dhcpv4`, `network_traffic_dns`, `network_traffic_flow`, `network_traffic_http`, `network_traffic_icmp`, `network_traffic_mongodb`, `network_traffic_mysql`, `network_traffic_nfs`, `network_traffic_pgsql`, `network_traffic_redis`, `network_traffic_sip`, `network_traffic_thrift`, `network_traffic_tls`.

The collector composes the record from Microsoft Graph replies, in a layout Microsoft doesn't publish.

`o365_metrics_entra_agent`, `o365_metrics_entra_alerts`, `o365_metrics_entra_features`, `o365_metrics_entra_id_users`, `o365_metrics_tenant_settings`.

No public page of the DefensePro line format was found.

`radware_defensepro`.
