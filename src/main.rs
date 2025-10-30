use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Runtime;
use tokio::task::spawn_blocking;
use tokio::task::spawn;


#[tokio::main]
async fn main() {
    let body = async {};
/*    let handle = tokio::spawn(async {
        "return value"
    });*/
    //let run = Runtime::new().unwrap();
    //run.block_on(say_world());
    //
    let world = say_world();
    spawn_blocking(|| {
        println!("Now running on a worker thread");
    });
    spawn(say_world()).await;
    tokio::join!();
    //let handle = run.spawn(say_world());
    //let res = handle.is_finished();
    //println!("{:?}", res);

    //let out = handle.await.unwrap();
    //println!("Got {}", out);

 /*   let listener = TcpListener::bind("127.0.0.1:6500").await.unwrap();

    loop {
        let (socket, _) = listener.accept().await.unwrap();
        tokio::spawn(async move {

            process(socket).await;

        });

    }*/
}

//async fn process(socket: TcpStream) {
//    let mut connection = 

//}
//
async fn say_world() {
    println!("world");
}
