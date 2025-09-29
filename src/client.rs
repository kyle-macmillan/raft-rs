use std::error::Error;

use raft::key_val_client::KeyValClient;
use raft::GetRequest;

pub mod raft {
    tonic::include_proto!("raft");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut client = KeyValClient::connect("http://[::1]:50051").await?;

    let req = tonic::Request::new(GetRequest {
        key: "Hello world".into(),
    });

    let resp = client.get(req).await?;

    println!("RESPONSE={:?}", resp);

    Ok(())
}
