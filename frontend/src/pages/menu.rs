use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;
use wasm_bindgen::{JsCast, UnwrapThrowExt};
use web_sys::{HtmlInputElement, InputEvent};
use gloo_net::http::Request;
use itertools::Itertools;

use common::*; // video is defined there, shared with backend
use crate::pages::phone::Phone;
use crate::pages::watch::Watch;

//const BACKEND: &str = "http://bors.greece.local:9000";

#[derive(Properties, PartialEq)]
pub struct Props {
}
pub struct Menu {
  videos: Vec<Video>,
  filtered_videos: Vec<Video>,
  filter: String,
  selected_video: Video,
  show_archived: bool,
}

pub enum Msg {
  FilterVideos(String),
  SetVideos(Vec<Video>),
  WatchVideo(Video),
  ArchivedVideos(),
  DeleteVideo(Video),
  ArchiveVideo(Video),
}
impl Component for Menu {
  type Message = Msg;
  type Properties = Props;
  fn create(ctx: &Context<Self>) -> Self {
    Self::fetch_videos(ctx);
    Self {
      videos: vec![],
      filtered_videos: vec![],
      filter: "".to_string(),
      selected_video: Video::default(),
      show_archived: false,
    }
  }
  fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
    match msg {
      Msg::FilterVideos(filter) => {
        self.filter = filter.clone();
        let arch = self.show_archived.clone();
        let cv: Vec<Video> = self.videos.clone()
          .into_iter()
          .filter(|v| v.name.to_lowercase().contains(&filter.to_lowercase().as_str()))
          .filter(|x| x.archived == arch)
          .sorted_by(|a, b| a.name.cmp(&b.name))
          .collect();
          self.filtered_videos = cv;
        true // Return true to trigger a re-render
      }
      Msg::SetVideos(videos) => {
        let arch = self.show_archived.clone();

        self.videos = videos.clone();
        let videos_sorted = videos.clone()
          .into_iter()
          .filter(|v| v.name.to_lowercase().contains(&self.filter.to_lowercase().as_str()))
          .filter(|x| x.archived == arch)
          .sorted_by(|a, b| a.name.cmp(&b.name))
          .collect();

        //videos_sorted.sort_by(|a, b| a.name.cmp(&b.name));
        self.filtered_videos = videos_sorted;
        true
      }
      Msg::DeleteVideo(v) => {
        Self::delete_video(v.clone());
        let vname = v.name.clone();
        self.videos = self.videos.clone();
        let vs: Vec<Video> = self.filtered_videos.clone()
            .into_iter()
            .filter(|p| p.name != vname).collect();

        self.filtered_videos = vs;
        true
      }
      Msg::ArchiveVideo(v) => {
        Self::archive_video(v);
        false
      }
      Msg::WatchVideo(v) => {
        self.selected_video = v;
        true
      }
      Msg::ArchivedVideos() => {
        if self.show_archived { self.show_archived = false; }
        else {  self.show_archived = true; }
        let arch = self.show_archived.clone();
        let cv: Vec<Video> = self.videos.clone()
          .into_iter()
          .filter(|x| x.archived == arch)
          .filter(|v| v.name.to_lowercase().contains(&self.filter.to_lowercase().as_str()))
          .sorted_by(|a, b| a.name.cmp(&b.name))
          .collect();
        self.filtered_videos = cv.clone();

        true
      }
    }

  }
  fn view(&self, ctx: &Context<Self>) -> Html {
    let link = ctx.link();
    let is_selected = self.selected_video.clone();
    //let is_archived = self.show_archived.clone();
    let oninput = link.callback(|e: InputEvent| {
        let event: Event = e.dyn_into().unwrap_throw();
        let event_target = event.target().unwrap_throw();
        let target: HtmlInputElement = event_target.dyn_into().unwrap_throw();
        Msg::FilterVideos(target.value())
    });
    let ontoggle = {
      ctx.link().callback(move |_| Msg::ArchivedVideos())
    };
    let onarchive = {
      let which_video = is_selected.clone();
      ctx.link().callback(move |_| Msg::ArchiveVideo(which_video.clone()))
    };
    let ondelete = {
      let which_video = is_selected.clone();
      ctx.link().callback(move |_| Msg::DeleteVideo(which_video.clone()))
    };


    html!{
      <>
        <h3>{ format!("Total {} {}", self.filtered_videos.clone().len(), self.show_archived.to_string()) }</h3>
        <div class="field-body"><div class="field"><p class="field">
            <input
            class="input is-small"
            placeholder="Filter..."
            {oninput} />
        </p></div></div>
        <input
          type="checkbox"
          id="toggle-all"
          checked={self.show_archived}
          //checked={is_archived.clone()}
          onclick={ontoggle}
        />
         <label for="toggle-all">{ " Show Archived " }</label>
        <ul>
            for video in &*self.filtered_videos {

              <li key={video.id}
                  onclick={
                    let vid = video.clone();
                    ctx.link().callback(move |_|
                      Msg::WatchVideo(vid.clone()))
                  }
                  class={format!("menu_item_{}", video.archived)}
                  >

                  { &video.name }
              </li>


            }
        </ul>
        //If a video has been selected, loading it to be watched
        <div class="top">

            <span class="title">{ self.selected_video.name.to_string() }
                 <button onclick={ onarchive } class="button">{ "Archive" }</button>
                 <button onclick={ ondelete } class="button">{ "Delete" }</button>
            </span>
            <Watch vid={ self.selected_video.clone() } />
        </div>
        //Phone component to allow import of new surveillance videos onto the backend
        <Phone />
      </>
    }
  }
}
impl Menu {
  fn fetch_videos(ctx: &Context<Self>) {
    let link = ctx.link().clone();

      spawn_local(async move {
          let fetched_videos: Vec<Video> =
          Request::get("/api/v1/list/")
              .header("Content-Type", "application/json")
              .send()
              .await
              .unwrap()
              .json()
              .await
              .expect("Failed to parse JSON");

          // Send message back to update component state
          link.send_message(Msg::SetVideos(fetched_videos));
      });
  }
  fn archive_video(v: Video) {
    let vidreq: VideoRequest = common::VideoRequest{name: v.name.to_string(),
        path: v.path.to_string()};

    let jsonbody = serde_json::to_string(&vidreq).expect("Failed");

    spawn_local(async move {
      let _ = Request::post("/api/v1/archive")
        .header("Content-Type", "application/json")
        .body(jsonbody.to_string())
        .expect("DRAMA")
        .send()
        .await;
    })
  }
  fn delete_video(v: Video) {
    let vidreq: VideoRequest = common::VideoRequest{name: v.name.to_string(),
        path: v.path.to_string()};

    let jsonbody = serde_json::to_string(&vidreq).expect("Failed");

    spawn_local(async move {
      let _ = Request::post("/api/v1/remove")
        .header("Content-Type", "application/json")
        .body(jsonbody.to_string())
        .expect("DRAMA")
        .send()
        .await;
    })
  }
}

