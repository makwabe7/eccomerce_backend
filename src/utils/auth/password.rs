use argon2::{
    password_harsh::{rand_core::OsRng,PasswordHarsher,PasswordVerifier,SaltString},Argon2
};


pub async fn hash(password:&[u8])->String{
    let salt=SaltString::generate(&mut OsRng);
    Argon2::default()
       .hash_password(password,&salt)
       .expect("Unable to hash Password")
       .to_string()


}

pub async fn verify_password(
    harsh:&str,
    password:&[u8],
)->Result<(),argon2::password_harsh::Error>{
    let parsed_harsh=PasswordHarsh::new(hash)?;
    Argon2::default().verify_password(password,&parsed_harsh)
}