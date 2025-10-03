use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use tonic::{transport::Server, Request, Response, Status};

use raft::key_val_server::{KeyVal, KeyValServer};
use raft::{GetRequest, PutRequest, ServerResponse};

pub mod raft {
    tonic::include_proto!("raft");
}

#[derive(Debug, Default)]
pub struct MyServer {
    kv: Arc<Mutex<BTreeMap<String, i32>>>,
}

#[tonic::async_trait]
impl KeyVal for MyServer {
    async fn get(&self, request: Request<GetRequest>) -> Result<Response<ServerResponse>, Status> {
        let key = request.into_inner().key;
        let kv = self.kv.clone();
        let mut resp = ServerResponse { val: 0 };
        if let Some(val) = kv.lock().unwrap().get(&key) {
            resp.val = *val;
        }
        Ok(Response::new(resp))
    }

    async fn put(&self, request: Request<PutRequest>) -> Result<Response<ServerResponse>, Status> {
        let req = request.into_inner();
        let key = req.key;
        let val = req.val;
        let mut resp = ServerResponse { val: 0 };

        let kv = self.kv.clone();
        if let Some(val) = kv.lock().unwrap().insert(key, val) {
            resp.val = val;
        }

        Ok(Response::new(resp))
    }

    async fn delete(
        &self,
        request: Request<GetRequest>,
    ) -> Result<Response<ServerResponse>, Status> {
        println!("Got get request: {:?}", request);
        let key = request.into_inner().key;
        let kv = self.kv.clone();
        let mut resp = ServerResponse { val: 0 };

        if let Some(val) = kv.lock().unwrap().remove(&key) {
            resp.val = val;
        }
        Ok(Response::new(resp))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let raft_server = MyServer::default();

    Server::builder()
        .add_service(KeyValServer::new(raft_server))
        .serve(addr)
        .await?;

    Ok(())
}
