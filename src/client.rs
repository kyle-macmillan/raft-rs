use std::error::Error;

use raft::key_val_client::KeyValClient;
use raft::{GetRequest, PutRequest};

pub mod raft {
    tonic::include_proto!("raft");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut client = KeyValClient::connect("http://[::1]:50051").await?;

    let req = tonic::Request::new(PutRequest {
        key: "Kyle".into(),
        val: 27,
    });

    let resp = client.put(req).await?;

    println!("RESPONSE={:?}", resp.into_inner().val);
    let req1 = tonic::Request::new(PutRequest {
        key: "Helen".into(),
        val: 25,
    });

    let resp1 = client.put(req1).await?;

    println!("RESPONSE={:?}", resp1.into_inner().val);

    let req2 = tonic::Request::new(GetRequest { key: "Kyle".into() });

    let resp2 = client.get(req2).await?;

    println!("RESPONSE={:?}", resp2.into_inner().val);

    Ok(())
}
