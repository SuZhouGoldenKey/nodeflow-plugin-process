# Process plugin guide

This plugin requires the host's `process` capability. If it is not granted, the plugin registers no process nodes. This standalone version retains the original plugin and node IDs; do not load it alongside the bundled copy.

## Run the safe example

Open **Read a demo environment variable** under **Help → Examples**. It reads only `NODEFLOW_DEMO_MESSAGE`. If unset, the result is `value=demo-unset` and `exists=false`. To test a real value, set the variable to non-sensitive text before launching NodeFlow. Opening the example does not run it.

The plugin also provides command lookup and process execution nodes. Run only explicitly authorized local programs and do not use secrets as demo data.
