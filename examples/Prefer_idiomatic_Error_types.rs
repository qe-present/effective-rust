use std::path::PathBuf;
use thiserror::Error;
#[derive(Error, Debug)]
pub enum CompressError{
    #[error("IO 错误：{0}")]
    IO(#[from] std::io::Error),
    #[error("图片解码失败：{0}")]
    Decode(String),
    #[error("参数越界：质量必须是1-100，当前是{got}")]
    BadQuality{
        got:u8
    }
}
pub fn compress(path:PathBuf,quality:u8)->Result<Vec<u8>,CompressError>{
    if quality==0 || quality>100{
        return Err(CompressError::BadQuality { got: quality});
    }
    // 自动From<io::Error>
    let bytes=std::fs::read(path)?;
    if bytes.len()<0{
        return Err(CompressError::Decode("文件太短".into()))
    }
    // “假装压缩”= 把文件内容掐头去尾只留前 quality 个字节，然后包成 Ok 返回
    Ok(bytes.into_iter().take(quality as usize).collect())
}

fn main() -> anyhow::Result<()> {
    // let out = compress("docs/asset/img.ppg".into(), 101)?;
    let out = compress("docs/asset/img.png".into(), 99)?;
    std::fs::write("photo_small.jpg", out)?;
    Ok(())
}