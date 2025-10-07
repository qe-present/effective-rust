use derive_builder::Builder;

#[derive(Builder,Debug)]
#[builder(build_fn(validate = "Self::validate"))]
pub struct Config{
    pub db_host: String,
    #[builder(default="3306")]
    pub db_port: u16,
    #[builder(default="16")]
    pub pool_size: u8,
}
impl ConfigBuilder {
    fn validate(&self) -> Result<(),String> {
        if let Some(port)=self.db_port{
            if port==0{
                return Err("db_port=0".to_string());
            }
        }
        Ok(())
    }
}

fn main()->Result<(),Box<dyn std::error::Error>> {
    let cfg=ConfigBuilder::default()
        .db_port(3306)
        .db_host("localhost".to_string())
        .pool_size(5)
        .build()?;
    println!("cfg={:?}",cfg);
    Ok(())
}