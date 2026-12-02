use laravel::auth::{Auth, EmailVerification, MustVerifyEmail};
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> View {
    view("auth.login", ())
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;
    Ok(Redirect::to("/"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/login"))
}

pub async fn show_confirm_password() -> View {
    view("auth.confirm_password", ())
}

pub async fn confirm_password(session: Session, Valid(_form): Valid<ConfirmPassword>) -> Redirect {
    session.put("auth.password_confirmed_at", laravel::now().timestamp().as_second());
    Redirect::to("/")
}

#[laravel::auth::page(verification_notice)]
pub async fn verification_notice(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::to("/").into_response();
    }
    view("auth.verify_email", data! { email => &user.email }).into_response()
}

pub async fn resend_verification(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    verification.send_link(&user).await?;
    Ok(Redirect::back().with("status", "We've sent you a new verification link."))
}

#[laravel::auth::page(verify_email)]
pub async fn verify_email(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;
    Ok(Redirect::to("/").with("status", "Your email is verified."))
}
