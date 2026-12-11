use moosle_core::{Error, News};
use tauri::State;

use crate::Newsroom;

#[tauri::command]
pub(crate) fn cached_news(news: State<'_, Newsroom>) -> Result<Option<News>, Error> {
    news.cached()
}

#[tauri::command]
pub(crate) async fn refresh_news(news: State<'_, Newsroom>) -> Result<News, Error> {
    news.refresh().await
}
