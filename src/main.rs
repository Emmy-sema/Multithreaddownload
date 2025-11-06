use crate::thread::JoinHandle;
use reqwest::StatusCode;
use reqwest::blocking::Response;
use std::fs;
use std::io::Write;
use reqwest::header::CONTENT_TYPE;
use std::thread;
use std::time::Instant;

fn get_request(url: &str) -> Result<Response, String>{
    // get request for data
    let res = reqwest::blocking::get(url).unwrap();
    


    match res.status() {
        StatusCode::OK => Ok(res),
        StatusCode::PAYLOAD_TOO_LARGE  => Err("Payload too large".to_string()),
        s => Err(format!("Status code {:?}", s))
    }
    
}

fn download(payload:Response,file_name:&str) -> Result<String,String>{
    // conver to bytes
    let data = match payload.bytes(){
        Ok(data) => data,
        Err(err) => {
            return Err(format!("something went wrong: {:?}",err))
            
        }
    };

    // file path
    let mut file_path: String = "downloads/".to_string();
    file_path.push_str(file_name);

    // create file
    let mut file = match fs::File::create(&file_path){
        Ok(f) => f,
        Err(err) => {
            return Err(format!("something went wrong: {:?}",err))
            
        }
    };

    // download
    match file.write_all(&data){
        Ok(_) => Ok(format!("Successfully saved to {}", file_path)),
        Err(err) => {
            Err(format!("something went wrong: {:?}",err))
        }

    }
}

fn handle_download(mut name:String, url: &str) -> Result<String,String>{
    
    
    // make a get request for the data
    let res = match get_request(url) { 
        Ok(res) => {
            res
        }
        Err(err) => {
            return Err(format!("Err: {:?}",err));
            
        }
    };
    
    // get the type of file
    let content_type = match res.headers().get(CONTENT_TYPE){
        Some(res) => match res.to_str(){
            Ok(v) => v,
            Err(e) => {
                return Err(format!("Invalidd Content-Type: {:?}",e));
            }
        },
        None =>{
            return Err(format!("Error: Missing Content-Type header"));
            
        }
    };

    let file_name_and_type = match content_type.split("/").last(){
        Some(res) => {
            name.push_str(".");
            name.push_str(res);
            name
        },
        None => {
            return Err(format!("Error: file extention not found"));
        }
        
    };

    // download the file
    match download(res, &file_name_and_type){
        Ok(res) => Ok(res),
        Err(err) => Err(format!("err: {:?}",err))
    }

    
    

}

fn main() {
    let urls: Vec<&str> = vec![
                        "https://constitutioncenter.org/media/files/constitution.pdf",
                        "https://www.constitutionallawenforcement.us/docs/Bill-of-Rights-Full-Text.pdf",
                        "https://uscode.house.gov/download/annualhistoricalarchives/pdf/OrganicLaws2006/decind.pdf"
                        ];
    let names: Vec<String> = vec![
                                "Constitution".to_string(),
                                "Bill_of_rights".to_string(),
                                "Declaration_of_independence".to_string()];

    let start = Instant::now();
    let mut all_threads: Vec<JoinHandle<()>> = vec![];
    for i in 0..urls.len(){
        let name = names[i].clone();
        let url = urls[i];
        let handle = thread::spawn(move ||{
            
            match handle_download(name,url){
                Ok(res) => println!("{:?}",res),
                Err(err) => println!("{:?}",err),
            }

        });
        all_threads.push(handle);    
    };

    for handle in all_threads{
        handle.join().unwrap();
    };

    let time = start.elapsed();

    println!("completed in {:.2?}",time)
    
    
}
