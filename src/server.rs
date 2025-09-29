use tonic::{transport::Server, Request, Response, Status};

use raft::key_val_server::{KeyVal, KeyValServer};
use raft::{GetRequest, PutRequest, ServerResponse};

pub mod raft {
    tonic::include_proto!("raft");
}

#[derive(Debug, Default)]
pub struct MyServer {}

#[tonic::async_trait]
impl KeyVal for MyServer {
    async fn get(&self, request: Request<GetRequest>) -> Result<Response<ServerResponse>, Status> {
        println!("Got get request: {:?}", request);

        let resp = ServerResponse { val: 42 };

        Ok(Response::new(resp))
    }

    async fn put(&self, request: Request<PutRequest>) -> Result<Response<ServerResponse>, Status> {
        println!("Got get request: {:?}", request);

        let resp = ServerResponse { val: 42 };

        Ok(Response::new(resp))
    }

    async fn delete(
        &self,
        request: Request<GetRequest>,
    ) -> Result<Response<ServerResponse>, Status> {
        println!("Got get request: {:?}", request);

        let resp = ServerResponse { val: 42 };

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
