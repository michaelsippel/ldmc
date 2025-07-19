use {
    std::{
        collections::HashMap
    },
    rocket::{
        form::Form,
        response::Redirect,
        http::{Cookie, CookieJar},
        State
    },
    async_mutex::Mutex,
    crate::passwd::PasswdBase,
};

pub struct Sessions {
    pub next_sid: Mutex<usize>,
    pub sessions: Mutex<HashMap<String, String>>,
    pub passbase: Mutex<PasswdBase>
}

impl Sessions {
    async fn gen_session_id(&self) -> String {
        let mut ns = self.next_sid.lock().await;
        let sid = *ns;
        *ns += 1;

        format!("{}", sid)
    }
}

#[derive(FromForm, Debug)]
pub struct LoginForm {
    user: String,
    pass: String,
}

#[post("/authenticate?<lang>&<redirect>", format = "form", data = "<login_form>")]
pub async fn authenticate(lang: &str, redirect: Option<String>, sessions: &State<Sessions>, login_form: Form<LoginForm>, cookies: &CookieJar<'_>) -> Redirect {
    async_std::task::sleep(std::time::Duration::from_millis(100)).await;

    if sessions.passbase.lock().await.verify_passwd(&login_form.user, &login_form.pass) {
        let session_id = sessions.gen_session_id().await;
        cookies.add_private(Cookie::new("session_id", session_id.clone()));

        println!("authenticated session {} with user {}", session_id, login_form.user);
        sessions.sessions.lock().await.insert(String::from(&session_id), String::from(&login_form.user));

        if let Some(r) = redirect {
            let encoded_path = r.split('/')
                .map(|segment|
                     rocket::http::RawStr::into_cow_str(
                         rocket::http::RawStr::percent_encode(segment.into())
                     )
                     .into_owned()
                     .chars()
                     .collect::<Vec<_>>()
                )
                .intersperse("/".to_string().chars().collect::<Vec<_>>())
                .flatten()
                .collect::<String>();

            eprintln!("redirect to {}", encoded_path);
            Redirect::to(encoded_path)
        } else {
            Redirect::to(format!("/customer/messages?lang={}", lang))
        }
    } else {
        async_std::task::sleep(std::time::Duration::from_millis(rand::random::<u64>() % 1000)).await;
        Redirect::to(format!("/auth-error?lang={}", lang))
    }
}

#[get("/logout?<lang>")]
pub async fn logout(lang: &str, sessions: &State<Sessions>, cookies: &CookieJar<'_>) -> Redirect {
    if let Some(token) = cookies.get_private("session_id") {
        println!("deauthenticated session {}", token);
        sessions.sessions.lock().await.remove(&String::from(token.value()));
        cookies.remove_private(Cookie::named("session_id"));
    }

    Redirect::to(format!("/login?lang={}", lang))
}
