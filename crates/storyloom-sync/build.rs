fn main() {
    connectrpc_build::Config::new()
        .descriptor_set("proto/sync.pb")
        .files(&["sync.proto"])
        .include_file("_connectrpc.rs")
        .compile()
        .expect("generate official ConnectRPC service");
}
