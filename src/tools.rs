use crate::CommandExt;
use super::*;

use std::process::{Command, Stdio};
use std::net::{IpAddr, TcpStream, ToSocketAddrs};
#[cfg(windows)]
use serde::Deserialize;
use crate::SavedProfile;
#[cfg(windows)] use crate::tunnel::system_program;

fn lang(ru:&'static str,en:&'static str)->&'static str { if ENGLISH.get(){en}else{ru} }
fn dir()->std::path::PathBuf {std::env::current_exe().expect("Client executable").parent().expect("Client directory").to_owned()}
fn launch(program:std::path::PathBuf)->Command{
    let mut cmd=Command::new(program);
    cmd.creation_flags(0x08000000).stdin(Stdio::null()).stderr(Stdio::null());
    cmd
}
#[cfg(windows)]
#[derive(Default,Deserialize)]
struct Setup{names:Vec<String>,version:String,index:usize,auto:u8,game:u8}
#[cfg(windows)]
#[derive(Deserialize)]
struct ControlSample{discord:u32,youtube:u32,discord_error:String,youtube_error:String}
#[cfg(windows)]
#[derive(Deserialize)]
struct Score{
    before:Option<ControlSample>,after:Option<ControlSample>,
    name:String,discord:u32,youtube:u32,
    #[serde(default)] discord_error:String,
    #[serde(default)] youtube_error:String,
}
#[cfg(windows)]
fn controls(scores:&[Score])->Option<(&ControlSample,&ControlSample)>{
    let first=scores.first()?;
    Some((first.before.as_ref()?,first.after.as_ref()?))
}
#[cfg(windows)]
fn best(scores:&[Score])->Option<&Score>{
    let (a,b)=controls(scores)?;
    let d=a.discord==0 && b.discord==0;
    let y=a.youtube==0 && b.youtube==0;
    scores.iter().filter(|s|{
        let gain=(d && s.discord>0)||(y && s.youtube>0);
        let lost=(!d && s.discord==0)||(!y && s.youtube==0);
        gain && !lost
    }).min_by_key(|s|(s.discord==0 || s.youtube==0,
        if d{u64::from(s.discord)}else{0}+if y{u64::from(s.youtube)}else{0}))
}
#[cfg(windows)]
fn outcome(ms:u32,reason:&str)->String{
    if ms>0{return format!("{} {}",ms,tr("мс"))}
    match reason{
        "curl 6"=>lang("Ошибка DNS","DNS error"),
        "curl 7"=>lang("Нет соединения","Connect failed"),
        "curl 28"=>lang("Тайм-аут","Timed out"),
        "curl 35"=>lang("Ошибка TLS","TLS error"),
        "curl 60"=>lang("Сертификат","Certificate error"),
        "curl 56"=>lang("Сбой приёма","Receive error"),
        "curl 52"=>lang("Пустой ответ","Empty reply"),
        "engine"=>lang("Сбой Zapret","Zapret stopped"),
        ""|"unknown"=>lang("Нет данных","No details"),
        other=>other
    }.to_owned()
}
#[cfg(windows)]
fn strategy_picker(ui:&mut Ui,setup:&mut Setup){
    let w=ui.available_width().min(430.);
    let r=ui.add(egui::Button::new("").min_size(vec2(w,40.)).corner_radius(10)
        .fill(background()).stroke(Stroke::new(1_f32,border())));
    let id=ui.make_persistent_id("zapret-strategies");
    if r.clicked(){ui.memory_mut(|m|m.toggle_popup(id));}
    ui.painter().text(r.rect.left_center()+vec2(13.,0.),Align2::LEFT_CENTER,
        &setup.names[setup.index],FontId::proportional(14.),text_color());
    paint_menu_arrow(ui,r.rect.shrink(5.));
    let mut anchor=r.clone();
    anchor.rect=anchor.rect.translate(vec2(0.,4.));
    egui::popup::popup_below_widget(ui,id,&anchor,egui::popup::PopupCloseBehavior::CloseOnClickOutside,|ui|{
        egui::ScrollArea::vertical().max_height(240.).show(ui,|ui|{
            for (i,name) in setup.names.iter().enumerate(){
                let chosen=i==setup.index;
                let b=egui::Button::new(RichText::new(name).color(if chosen{accent()}else{text_color()}))
                    .corner_radius(8).fill(if chosen{hover_color()}else{Color32::TRANSPARENT});
                if ui.add_sized(vec2((w-24.).max(60.),32.),b).clicked(){
                    setup.index=i;
                    ui.memory_mut(|m|m.close_popup());
                }
            }
        });
    });
}
#[cfg(windows)]
fn load<T:serde::de::DeserializeOwned+Default>(name:&str)->T {
    std::fs::read(dir().join("Flowseal").join(name)).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default()
}
#[derive(Default)]
pub(super) struct Tools {
    pub page:u8,open:bool,
    #[cfg(windows)]confirm_remove:bool,#[cfg(windows)]finished:bool,
    #[cfg(windows)] ticket:String, #[cfg(windows)] zap_time:Option<Instant>, check_time:Option<Instant>,
    counts:std::sync::Arc<std::sync::Mutex<(usize,usize)>>,
    #[cfg(windows)] setup:Setup, #[cfg(windows)] scores:Vec<Score>,#[cfg(windows)] running:bool,#[cfg(windows)] latest:String,
    #[cfg(windows)] zap:Option<JoinHandle<Result<(bool,String),String>>>,#[cfg(windows)] task:String,#[cfg(windows)] last:Option<Instant>,#[cfg(windows)] status:String,
    mode:usize,sites:String,manual:bool,remote:bool,admin:usize,ip:String,port:String,
    worker:Option<JoinHandle<Result<Report,String>>>,result:Option<Result<Report,String>>,
}
#[cfg(windows)]
fn zap_command()->Result<Command,String>{
    let mut cmd=launch(system_program(r"WindowsPowerShell\v1.0\powershell.exe")?);
    cmd.args(["-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-File"]).arg(dir().join("tools-zapret.ps1"));
    Ok(cmd)
}
fn progress(ui:&mut Ui,label:&str,percent:Option<usize>,since:Option<Instant>){
    let elapsed=since.map_or(0,|t|t.elapsed().as_secs());
    ui.add_space(10.);
    ui.horizontal_wrapped(|ui|{
        ui.spinner();
        ui.strong(label);
        if let Some(n)=percent{ui.colored_label(accent(),format!("{n}%"));}
        ui.label(RichText::new(format!("·  {:02}:{:02}",elapsed/60,elapsed%60)).color(muted()));
    });
    if let Some(n)=percent{
        ui.add_space(4.);
        let (r,_)=ui.allocate_exact_size(vec2(ui.available_width(),6.),egui::Sense::hover());
        ui.painter().rect_filled(r,3,border());
        if n>0{ui.painter().rect_filled(egui::Rect::from_min_size(r.min,vec2(r.width()*n.min(100) as f32/100.,6.)),3,accent());}
    }
}
#[cfg(windows)]
fn step(ticket:&str)->serde_json::Value{
    let v:serde_json::Value=load("progress.json");
    if v["ticket"]==ticket{v}else{serde_json::Value::Null}
}
#[cfg(windows)]
fn run_zap(task:&str,index:usize,auto:u8,game:u8,ticket:String)->Result<(bool,String),String>{
    let mut latest=String::new();
    if task=="Check" {
        let out=launch(system_program("curl.exe")?).args(["-q","--silent","--fail","--max-time","18",
            "https://api.github.com/repos/Flowseal/zapret-discord-youtube/releases/latest"]).output().map_err(|e|e.to_string())?;
        let data:serde_json::Value=serde_json::from_slice(&out.stdout).map_err(|_|"GitHub API")?;
        latest=data["tag_name"].as_str().ok_or("GitHub API")?.to_owned();
    }else if task!="State"{
        let status=zap_command()?.args(["-Action","Elevate","-Task",task,"-Ticket",&ticket,"-Index",&index.to_string(),"-Auto",&auto.to_string(),"-Game",&game.to_string()])
            .stdout(Stdio::null()).status().map_err(|e|e.to_string())?;
        if !status.success(){return Err(match status.code(){
            Some(6)=>"Zapret already running outside SSH Tunnel.",
            Some(7)=>"Stop Zapret before updating.",
            Some(9)=>"Zapret is busy.",
            Some(1223)=>"UAC cancelled.",
            Some(11)=>"Failed to request elevation.",
            Some(12)=>"Invalid installation directory.",
            _=>return Err(format!("Zapret · {} · {}",status,step(&ticket)["message"].as_str().unwrap_or("PowerShell"))),
        }.into())}
    }
    let status=zap_command()?.args(["-Action","State"]).stdout(Stdio::null()).status().map_err(|e|e.to_string())?;
    Ok((status.success(),latest))
}

struct Report {source:String,rows:Vec<serde_json::Value>,reachable:Option<Option<u128>>}
fn urls(input:&str)->Result<Vec<String>,String>{
    let mut list=Vec::new();
    for token in input.split(|c:char| c.is_whitespace()||c==','||c==';').filter(|v|!v.is_empty()){
        let text=if token.contains("://"){token.to_owned()}else{format!("https://{token}")};
        let u=url::Url::parse(&text).map_err(|_|"Invalid URL")?;
        if !matches!(u.scheme(),"http"|"https") || !u.username().is_empty() || u.password().is_some()
            || u.host_str().is_none() || u.port().is_some() || u.query().is_some() || u.fragment().is_some()
            || u.as_str().len()>1024 {return Err("Invalid URL".into())}
        if u.host_str().is_some_and(|h|h.starts_with('-')){return Err("Invalid URL".into())}
        if !list.contains(&u.to_string()){list.push(u.to_string())}
    }
    if list.is_empty() || list.len()>24{return Err("Enter 1–24 sites.".into())}
    Ok(list)
}
fn check(source:String,sites:Vec<String>,remote:Option<SavedProfile>,counts:std::sync::Arc<std::sync::Mutex<(usize,usize)>>)->Result<Report,String>{
    let data:serde_json::Value=if let Some(profile)=remote {
        let secret=Client::connection_secret(&profile)?;
        crate::invites::check_network(&profile,secret,&dir().join(if cfg!(windows){"diagnostics/remote.zip"}else{"../Resources/diagnostics/remote.zip"}))?
    } else {
        let mut command=launch(dir().join(if cfg!(windows){"diagnostics/rkn-check.exe"}else{"rkn-check"}));
        command.arg("--progress");
        for url in sites {command.arg(url);}
        let job=crate::tunnel_job::TunnelJob::new().map_err(|e|e.to_string())?;
        let mut proc=job.spawn(command.stdout(Stdio::piped())).map_err(|e|e.to_string())?;
        let pipe=proc.stdout.take().unwrap();
        let reader=thread::spawn(move||{
            use std::io::{BufRead,BufReader};
            let mut buf=Vec::new();
            for line in BufReader::new(pipe).lines(){
                let line=line?;
                if line.starts_with('{'){buf=line.into_bytes();continue}
                if let Some((a,b))=line.split_once(' '){
                    if let (Ok(n),Ok(total))=(a.parse::<usize>(),b.parse::<usize>()){
                        if n<=total && total<=10000{*counts.lock().unwrap()=(n,total);}
                    }
                }
            }
            Ok::<_,std::io::Error>(buf)
        });
        let start=Instant::now();
        loop{
            if let Some(status)=proc.try_wait().map_err(|e|e.to_string())?{
                if !status.success(){return Err("RKN Block Checker failed.".into())}
                break;
            }
            if start.elapsed()>Duration::from_secs(150){return Err("RKN Block Checker timeout.".into())}
            thread::sleep(Duration::from_millis(100));
        }
        let bytes=reader.join().map_err(|_|"RKN Block Checker")?.map_err(|e|e.to_string())?;
        serde_json::from_slice(&bytes).map_err(|_|"Invalid report.")?
    };
    let mut rows=Vec::new();
    for key in ["ad_hoc","whitelist","blacklist"]{
        if let Some(list)=data[key].as_array(){rows.extend(list.iter().take(100).cloned())}
    }
    if rows.is_empty(){return Err("Empty report.".into())}
    Ok(Report{source,rows,reachable:None})
}
fn reach(host:String,port:u16)->Result<Report,String>{
    let addrs=(host.as_str(),port).to_socket_addrs().map_err(|e|e.to_string())?;
    let time=addrs.take(4).find_map(|addr|{
        let now=Instant::now();
        TcpStream::connect_timeout(&addr,Duration::from_secs(4)).ok().map(|_|now.elapsed().as_millis().max(1))
    });
    Ok(Report{source:format!("{host} · TCP {port}"),rows:vec![],reachable:Some(time)})
}

impl Tools {
    pub fn sidebar(&mut self,ui:&mut Ui){
        let w=ui.available_width();
        let (r,response,hover)=control(ui,vec2(w,40.),tr("Другое"));
        ui.painter().rect_filled(r,9,mix(if self.page>0{row()}else{rail()},hover_color(),hover));
        let p=r.left_center()+vec2(16.,0.);
        let points=if self.open{[(-4.,-2.),(0.,2.),(4.,-2.)]}else{[(-2.,-4.),(2.,0.),(-2.,4.)]};
        ui.painter().add(egui::Shape::line(points.iter().map(|&(x,y)|p+vec2(x,y)).collect(),Stroke::new(1.6_f32,accent())));
        ui.painter().text(r.left_center()+vec2(32.,0.),Align2::LEFT_CENTER,tr("Другое"),FontId::proportional(14.),text_color());
#[cfg(windows)]
        if self.running{ui.painter().circle_filled(r.right_center()-vec2(14.,0.),3.5,mint());}
        if response.clicked(){self.open=!self.open}
        if self.open{
            for (id,label) in [#[cfg(windows)] (1,"Zapret"),(2,"RKN Block Checker")]{
                let (mut r,response,hover)=control(ui,vec2(w,36.),label);
                r.min.x+=12.;
                ui.painter().rect_filled(r,8,mix(if self.page==id{hover_color()}else{rail()},row(),hover));
                ui.painter().text(r.left_center()+vec2(11.,0.),Align2::LEFT_CENTER,label,FontId::proportional(13.),if self.page==id{accent()}else{muted()});
                if response.clicked(){self.page=id}
            }
        }
    }
#[cfg(windows)]
    fn begin(&mut self,task:&str){
        if self.zap.is_some(){return}
        let (index,auto,game)=(self.setup.index,self.setup.auto,self.setup.game);
        self.task=task.to_owned();
        if task!="State"{self.status.clear();}
        self.zap_time=Some(Instant::now());
        self.ticket=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_micros().to_string();
        let ticket=self.ticket.clone();
        if task=="Test"{self.finished=false;self.scores.clear();}
        if task!="State"{self.confirm_remove=false;}
        let task=self.task.clone();
        self.zap=Some(thread::spawn(move||run_zap(&task,index,auto,game,ticket)));
    }
    pub fn poll(&mut self,ctx:&egui::Context){
        if self.worker.as_ref().is_some_and(|t|t.is_finished()){
            self.result=Some(self.worker.take().unwrap().join().unwrap_or_else(|_|Err("RKN Block Checker".into())));
        }
        #[cfg(target_os="macos")]
        if self.worker.is_some(){ctx.request_repaint_after(Duration::from_millis(130));}
        #[cfg(windows)] {
        if self.zap.as_ref().is_some_and(|t|t.is_finished()){
            let result=self.zap.take().unwrap().join().unwrap_or_else(|_|Err("Zapret".into()));
            self.setup=load("state.json");
            match result{
                Ok((run,version))=>{
                    self.running=run;
                    if !version.is_empty(){self.latest=version}
                    if matches!(self.task.as_str(),"Fetch"|"Purge"){self.finished=false;self.scores.clear();}
                    if self.task=="Fetch"{self.latest=self.setup.version.clone();}
                    if self.task=="Test"{
                        self.scores=load("tests.json");
                        self.finished=!self.scores.is_empty() && self.scores.len()==self.setup.names.len();
                        if !self.finished{self.status=lang("Неполный отчёт проверки.","Incomplete test report.").into();}
                    }
                }
                Err(e)=>self.status=tr(&e).into()
            }

            self.last=Some(Instant::now());
        }
        if self.zap.is_some() || self.worker.is_some(){
            ctx.request_repaint_after(Duration::from_millis(130));
            if self.task=="Test" && self.zap.is_some() && self.last.is_none_or(|t|t.elapsed()>Duration::from_millis(500)){
                if !step(&self.ticket).is_null(){self.scores=load("tests.json");}self.last=Some(Instant::now());
            }
        }
        if self.page==1 && self.last.is_none_or(|t|t.elapsed()>Duration::from_secs(30)) && self.zap.is_none(){
            self.setup=load("state.json");
            if self.last.is_none() && !self.setup.names.is_empty(){
                self.scores=load("tests.json");
                self.finished=self.scores.len()==self.setup.names.len() &&
                    self.scores.iter().zip(&self.setup.names).all(|(s,n)|s.name==*n);
                if !self.finished{self.scores.clear();}
            }
            self.last=Some(Instant::now());
            if !self.setup.names.is_empty(){self.begin("State")}
        }
    }
    }
    pub fn paint(&mut self,ui:&mut Ui,client:&Client){
        #[cfg(windows)] if self.page==1{self.zapret(ui);return}
        self.checker(ui,client)
    }
#[cfg(windows)]
    fn zapret(&mut self,ui:&mut Ui){
        ui.horizontal(|ui|{
            let (icon, _) = ui.allocate_exact_size(vec2(20., 24.), Sense::hover());
            paint_action_icon(ui, icon.center(), "Zapret", accent());
            ui.heading("Zapret");
        });
        ui.label(RichText::new("Discord · YouTube    /    Flowseal").color(muted()));
        ui.add_space(8.);
        let busy=self.zap.is_some();
        let installed=!self.setup.names.is_empty();
        let mut action=None;
        surface(if self.running{palette(0x172f29,0xe3f6e8)}else{rail()},15,16).show(ui,|ui|{
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui|{
                ui.heading(if !installed{lang("Не установлен","Not installed")}else if self.running{tr("Подключено")}else{tr("Не подключено")});
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if ui.add_enabled_ui(installed&&!busy,|ui|tunnel_switch(ui,self.running)).inner.clicked(){
                        action=Some(if self.running{"Stop"}else{"Start"});
                    }
                });
            });
            if installed{
                ui.label(lang("Стратегия","Strategy"));
                let prev=self.setup.index;
                ui.add_enabled_ui(!busy,|ui|{
                    self.setup.index=self.setup.index.min(self.setup.names.len()-1);
                    strategy_picker(ui,&mut self.setup);
                });
                if prev!=self.setup.index && !busy{action=Some("Apply")}
            }
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled_ui(!busy,|ui|compact_pill(ui,
                    if !installed{"Установить Zapret"}else if self.running{"Отключить"}else{"Подключить"},176.,!self.running)).inner.clicked(){
                    action=Some(if !installed{"Fetch"}else if self.running{"Stop"}else{"Start"});
                }
                if installed{ui.label(RichText::new(format!("Flowseal {}",self.setup.version)).color(muted()));}
            });
            ui.label(RichText::new(lang("Изменения требуют UAC. Zapret использует драйвер WinDivert и работает независимо от VPN.","Changes require UAC. Zapret uses WinDivert and runs independently of the VPN.")).size(12.).color(muted()));
        });
        ui.add_space(7.);
        surface(rail(),14,14).show(ui,|ui|{
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled_ui(!busy,|ui|compact_pill(ui,tr("Проверить обновления"),190.,false)).inner.clicked(){action=Some("Check")}
                if !self.latest.is_empty(){
                    ui.label(format!("GitHub · {}",self.latest));
                    if self.latest==self.setup.version{ui.colored_label(mint(),lang("Актуально","Up to date"));}
                    else if installed && ui.add_enabled_ui(!busy&&!self.running,|ui|compact_pill(ui,lang("Обновить","Update"),110.,true)).inner.clicked(){action=Some("Fetch")}
                }
            });
            if installed{
                ui.add_space(8.);
                ui.add_enabled_ui(!busy,|ui|{
                    for (value,label) in [(&mut self.setup.auto,lang("Автозапуск при загрузке Windows","Start at Windows boot")),(&mut self.setup.game,lang("Игровой режим","Game mode"))]{
                        ui.horizontal(|ui|{
                            ui.label(label);
                            ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                                if tunnel_switch(ui,*value==1).clicked(){*value=1-*value;action=Some("Apply")}
                            });
                        });
                    }
                });
                ui.add_space(8.);
                ui.separator();
                ui.add_enabled_ui(!busy,|ui|{
                    if self.confirm_remove{
                        ui.label(lang("Остановить Zapret и удалить его службу, стратегии, настройки и результаты? Архив останется для переустановки.","Stop Zapret and remove its service, strategies, settings and results? The installer archive will be kept."));
                    }
                    ui.horizontal_wrapped(|ui|{
                        let label=if self.confirm_remove{lang("Подтвердить удаление","Confirm removal")}else{lang("Удалить Zapret","Remove Zapret")};
                        if ui.add(egui::Button::new(RichText::new(label).color(error_color())).corner_radius(9).stroke(Stroke::new(1_f32,border())).fill(rail()).min_size(vec2(156.,34.))).clicked(){
                            if self.confirm_remove{action=Some("Purge")}else{self.confirm_remove=true}
                        }
                        if self.confirm_remove && form_action(ui,tr("Отмена"),108.,false).clicked(){self.confirm_remove=false}
                    });
                });
            }
        });
        if !self.status.is_empty(){ui.colored_label(error_color(),&self.status);}
        if busy && self.task!="State"{
            let info=step(&self.ticket);
            let pct=info["percent"].as_u64().unwrap_or(0).min(100) as usize;
            match self.task.as_str(){
                "Fetch"=>{
                    let label=match pct{
                        0=>lang("Ожидание прав администратора","Waiting for administrator approval"),
                        5=>lang("Подготовка","Preparing"),
                        10=>lang("Получение версии","Getting release information"),
                        20=>lang("Загрузка с GitHub","Downloading from GitHub"),
                        30=>lang("Загрузка через GitHub API","Downloading via GitHub API"),
                        45=>lang("Проверка SHA-256","Verifying SHA-256"),
                        60=>lang("Распаковка Zapret","Extracting Zapret"),
                        80=>lang("Проверка стратегий","Validating strategies"),
                        _=>lang("Завершение установки","Finishing installation")
                    };
                    progress(ui,label,Some(pct),self.zap_time);
                },
                "Test"=>progress(ui,&format!("{}  {} / {}",tr("Проверка"),self.scores.len(),self.setup.names.len()),Some(pct),self.zap_time),
                _=>progress(ui,lang("Выполняется…","Working…"),None,self.zap_time)
            }
        }
        if installed{
            ui.add_space(7.);
            surface(rail(),14,14).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui|{
                    ui.strong(lang("Проверка стратегий · HTTPS","Strategy tests · HTTPS"));
                    if ui.add_enabled_ui(!busy,|ui|compact_pill(ui,tr("Проверить все"),152.,false)).inner.clicked(){action=Some("Test")}
                });
                ui.label(RichText::new(lang("Поочерёдный запуск всех стратегий временно изменит обработку трафика. По завершении предыдущая стратегия восстановится.","Tests temporarily change traffic handling. The previous strategy is restored afterwards.")).color(muted()).size(12.));
                let winner=if self.finished{best(&self.scores)}else{None};
                if self.finished{
                    ui.add_space(10.);
                    surface(card(),12,12).show(ui,|ui|{
                        ui.set_min_width(ui.available_width());
                        ui.strong(format!("{} · {}",lang("Проверка завершена","Test complete"),self.scores.len()));
                        if let Some((a,b))=controls(&self.scores){
                            {ui.label(lang("Без Zapret · HTTPS до / после","Without Zapret · HTTPS before / after"));}
                            for (name,x,y,ex,ey) in [("Discord",a.discord,b.discord,&a.discord_error,&b.discord_error),("YouTube",a.youtube,b.youtube,&a.youtube_error,&b.youtube_error)]{
                                ui.label(format!("{name} · {} / {}",outcome(x,ex),outcome(y,ey)));
                            }
                        }
                        if let Some(top)=winner{
                            ui.colored_label(accent(),format!("{} · {}",lang("Лучшая стратегия","Best strategy"),top.name));
                            ui.horizontal_wrapped(|ui|{
                                for (label,ms,reason) in [("Discord",top.discord,&top.discord_error),("YouTube",top.youtube,&top.youtube_error)]{
                                    ui.colored_label(if ms>0{mint()}else{error_color()},format!("{label} · {}",outcome(ms,reason)));
                                }
                            });
                            {ui.label(RichText::new(lang("Учитываем адреса, которые не отвечали в обеих контрольных проверках.","Only endpoints that failed both controls count as gains.")).size(12.).color(muted()));}
                            if let Some(i)=self.setup.names.iter().position(|v|v==&top.name){
                                if self.setup.index==i{ui.label(lang("Уже выбрана","Already selected"));}
                                else if ui.add_enabled_ui(!busy,|ui|form_action(ui,lang("Применить лучшую","Apply best"),184.,true)).inner.clicked(){
                                    self.setup.index=i;action=Some("Apply");
                                }
                            }
                        }else{
                            ui.label(match controls(&self.scores){
                                None=>lang("Нет контрольных замеров. Повторите проверку для сравнения.","No controls available. Run again to compare."),
                                Some((a,b)) if [a.discord,a.youtube,b.discord,b.youtube].iter().all(|v|*v>0)=>
                                    lang("Zapret не нужен для доступа к проверенным адресам Discord и YouTube. Возможно, у вас включён VPN.","You don’t need Zapret to reach the tested Discord and YouTube endpoints. A VPN may be active."),
                                Some((a,b)) if (a.discord>0)!=(b.discord>0)||(a.youtube>0)!=(b.youtube>0)=>
                                    lang("Контрольные результаты различаются. Вывод ненадёжен.","Control results changed. Comparison inconclusive."),
                                _=>lang("Устойчивого улучшения доступности не выявлено.","No consistent gain detected.")
                            });
                        }
                        if self.scores.iter().any(|s|(s.discord==0 && s.discord_error.is_empty()) || (s.youtube==0 && s.youtube_error.is_empty())){
                            ui.label(lang("В старом отчёте нет причин ошибок. Повторите проверку для уточнения.","Older results lack error details. Run the tests again."));
                        }
                    });
                }
                if !self.scores.is_empty(){
                    ui.add_space(8.);
                    egui::ScrollArea::horizontal().id_salt("zap-table").show(ui,|ui|{
                        egui::Grid::new("strategy-grid").striped(true).spacing(vec2(12.,6.)).show(ui,|ui|{
                            ui.strong(lang("Стратегия","Strategy"));ui.strong("Discord API");ui.strong("YouTube HTTPS");ui.end_row();
                            for score in &self.scores{
                                let active=self.setup.names.get(self.setup.index)==Some(&score.name);
                                let label=RichText::new(&score.name).size(13.).color(if active{accent()}else{text_color()});
                                if ui.add_enabled(!busy,egui::Button::new(label).corner_radius(7).fill(if active{hover_color()}else{Color32::TRANSPARENT}).min_size(vec2(0.,28.))).clicked(){
                                    if let Some(i)=self.setup.names.iter().position(|v|v==&score.name){self.setup.index=i;action=Some("Apply")}
                                }
                                for (discord,ms,reason) in [(true,score.discord,&score.discord_error),(false,score.youtube,&score.youtube_error)]{
                                    let gain=controls(&self.scores).is_some_and(|(a,b)|if discord{a.discord==0 && b.discord==0}else{a.youtube==0 && b.youtube==0});
                                    ui.colored_label(if ms==0{error_color()}else if gain{mint()}else{muted()},outcome(ms,reason)).on_hover_text(reason);
                                }
                                ui.end_row();
                            }
                        });
                    });
                }
            });
        }
        if let Some(task)=action{self.begin(task)}
    }
    fn checker(&mut self,ui:&mut Ui,client:&Client){
        ui.heading("RKN Block Checker");
        ui.label(RichText::new("MayersScott · 0.6.0").color(muted()));
        ui.add_space(8.);
        let busy=self.worker.is_some();
        let admins=client.profiles.entries.iter().filter(|p|manages_server(p)).collect::<Vec<_>>();
        let mut start=false;
        ui.add_enabled_ui(!busy,|ui|{
            if let Some(m)=selection_group(ui,"tools-mode",self.mode,&[(0,lang("Моя сеть","Network"),120.),(1,lang("Сайты","Sites"),100.),(2,lang("Сервер","Server"),115.)]){
                self.mode=m;self.result=None;
            }
            ui.add_space(10.);
            surface(rail(),14,15).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                let mut valid=true;
                match self.mode{
                    0=>{
                        ui.strong(lang("Есть ли ограничения в моей сети?","Are there restrictions on this network?"));
                        ui.label(lang("Проверка контрольных сайтов через текущее подключение. Активные VPN и Zapret влияют на результат.","Tests reference sites on the current connection. VPN and Zapret may affect results."));
                    },
                    1=>{
                        ui.label(lang("Домены или URL без параметров, по одному на строку","Domains or URLs without queries, one per line"));
                        if rounded(rail(),9,9).stroke(Stroke::new(1_f32,border())).show(ui,|ui|ui.add(egui::TextEdit::multiline(&mut self.sites).frame(false).desired_rows(4).desired_width(f32::INFINITY).hint_text("youtube.com\ndiscord.com"))).inner.changed(){self.result=None}
                    },
                    _=>{
                        if admins.is_empty(){self.manual=true;}
                        if let Some(v)=selection_group(ui,"server-source",self.manual,&[(false,lang("Мои серверы","My servers"),150.),(true,lang("Ввести IP","Enter IP"),130.)]){
                            self.manual=v;self.result=None
                        }
                        ui.add_space(10.);
                        let old=(self.ip.clone(),self.port.clone());
                        if self.manual{
                            let width=ui.available_width();
                            let mut address=|ui:&mut Ui|form_field(ui,lang("IP-адрес сервера","Server IP address"),egui::TextEdit::singleline(&mut self.ip).hint_text("IPv4 / IPv6"));
                            let mut port=|ui:&mut Ui|form_field(ui,lang("Порт TCP","TCP port"),egui::TextEdit::singleline(&mut self.port).char_limit(5).hint_text("22"));
                            if width>345.{
                                ui.horizontal_top(|ui|{
                                    let w=width-120.-ui.spacing().item_spacing.x;
                                    ui.allocate_ui_with_layout(vec2(w,60.),Layout::top_down(Align::Min),&mut address);
                                    ui.allocate_ui_with_layout(vec2(120.,60.),Layout::top_down(Align::Min),&mut port);
                                });
                            }else{address(ui);port(ui);}
                            valid=self.ip.trim().parse::<IpAddr>().is_ok();
                        }else if admins.is_empty(){
                            ui.label(lang("Нет профилей SSH с правами root.","No root SSH profiles."));valid=false;
                        }else{
                            self.admin=self.admin.min(admins.len()-1);
                            if egui::ComboBox::from_id_salt("admin-profile").width(300.).show_index(ui,&mut self.admin,admins.len(),|i|format!("{} · {}",admins[i].name,admins[i].connection.server)).changed(){self.result=None;}
                            if let Some(v)=selection_group(ui,"remote",self.remote,&[(false,lang("Доступность","Reachability"),154.),(true,lang("Сеть на сервере","Server network"),172.)]){
                                self.remote=v;self.result=None;
                            }
                        }
                        if !self.manual && self.remote{
                            ui.label(lang("На выбранном сервере через SSH временно запустится RKN Block Checker. Нужен Python 3.10+. Установка пакетов не требуется.","Runs RKN Block Checker temporarily over SSH. Requires Python 3.10+ on the server. No package installation."));
                        }else{
                            if !self.manual{
                                ui.add_space(6.);
                                ui.vertical(|ui|{
                                    ui.set_max_width(120.);
                                    form_field(ui,lang("Порт TCP","TCP port"),egui::TextEdit::singleline(&mut self.port).char_limit(5).hint_text("22"));
                                });
                            }
                            if old.0!=self.ip || old.1!=self.port{self.result=None;}
                            let invalid_port=!self.port.trim().is_empty() && self.port.trim().parse::<u16>().unwrap_or(0)==0;
                            let invalid_ip=self.manual && !self.ip.trim().is_empty() && !valid;
                            valid &= !invalid_port;
                            ui.add_space(4.);
                            if invalid_ip{ui.colored_label(error_color(),tr("Invalid IP"));}
                            else if invalid_port{ui.colored_label(error_color(),tr("Invalid port"));}
                            else{ui.label(RichText::new(lang("Проверка TCP-соединения с этого компьютера. По умолчанию используется порт 22.","Tests TCP from this computer. The default port is 22.")).size(12.).color(muted()));}
                        }
                    }
                }
                ui.add_space(8.);
                let label=match self.mode{
                    0=>lang("Проверить мою сеть","Check my network"),
                    1=>lang("Проверить сайты","Check sites"),
                    _ if self.remote&&!self.manual=>lang("Проверить по SSH","Check over SSH"),
                    _=>lang("Проверить доступность","Check availability")
                };
                start=ui.add_enabled_ui(valid,|ui|compact_pill(ui,label,215.,true)).inner.clicked();
            });
        });
        if start{
            let mode=self.mode;
            let sites=self.sites.clone();
            let port=self.port.trim().to_owned();
            let ip=self.ip.trim().to_owned();
            let server=if !self.manual && mode==2{admins.get(self.admin).copied().cloned()}else{None};
            let remote=self.remote&&!self.manual;
            let local=lang("Текущая сеть","Current network").to_owned();
            self.result=None;
            self.check_time=Some(Instant::now());
            self.counts=Default::default();
            let counts=self.counts.clone();
            self.worker=Some(thread::spawn(move||{
                match mode{
                    0=>check(local,vec![],None,counts),
                    1=>check(local,urls(&sites)?,None,counts),
                    _ if remote=>{
                        let p=server.ok_or("SSH profile required")?;
                        check(format!("SSH · {}",p.name),vec![],Some(p),counts)
                    },
                    _=>{
                        let host=if let Some(p)=server{p.connection.server}else{ip.parse::<IpAddr>().map_err(|_|"Invalid IP")?.to_string()};
                        let n=if port.is_empty(){22}else{port.parse::<u16>().ok().filter(|v|*v!=0).ok_or("Invalid port")?};
                        reach(host,n)
                    }
                }
            }));
        }
        if self.worker.is_some(){
            let (n,total)=*self.counts.lock().unwrap();
            if total>0{
                progress(ui,&format!("{}  {n} / {total}",lang("Проверено сайтов","Sites checked")),Some(n*100/total),self.check_time);
            }else{
                let label=if self.mode!=2{lang("Запуск проверки сайтов","Preparing site checks")}
                else if self.remote&&!self.manual{lang("Диагностика сети по SSH","Checking network over SSH")}
                else{lang("Подключение к TCP-порту","Connecting to TCP port")};
                progress(ui,label,None,self.check_time);
            }
        }
        if let Some(result)=&self.result{
            ui.add_space(8.);
            surface(rail(),14,14).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                match result{
                    Err(e)=>{ui.colored_label(error_color(),tr(e));},
                    Ok(r)=>{
                        ui.strong(&r.source);
                        if let Some(reach)=r.reachable{
                            if let Some(t)=reach{ui.colored_label(mint(),format!("{} · {t} {}",lang("Порт доступен","Port reachable"),tr("мс")));}
                            else{ui.colored_label(error_color(),lang("Соединение не установлено","Connection failed"));}
                            return;
                        }
                        let ok=r.rows.iter().filter(|v|v["verdict"]=="OK").count();
                        let signs=r.rows.iter().any(|v|matches!(v["verdict"].as_str(),Some("DNS_BLOCK"|"TCP_RESET"|"TLS_BLOCK"|"HTTP_STUB")));
                        let summary=if signs{lang("Есть признаки ограничений","Possible restrictions detected")}else if ok==r.rows.len(){lang("На проверенных сайтах ограничений не обнаружено","No restrictions on tested sites")}else{lang("Часть сайтов недоступна. Причина не установлена.","Some sites are unreachable. Cause unknown.")};
                        ui.colored_label(if ok==r.rows.len(){mint()}else{palette(0xf4ca80,0x765317)},format!("{summary} · OK {ok}/{}",r.rows.len()));
                        egui::ScrollArea::horizontal().show(ui,|ui|{
                            egui::Grid::new("report").striped(true).spacing(vec2(12.,8.)).show(ui,|ui|{
                                for title in [lang("Сайт","Site"),"DNS","TCP","TLS","HTTP",lang("Результат","Result")]{ui.strong(title);}
                                ui.end_row();
                                for row in &r.rows{
                                    let site=row["name"].as_str().unwrap_or("?");
                                    ui.add_sized([145.,20.],egui::Label::new(site).truncate()).on_hover_text(row["url"].as_str().unwrap_or(site));
                                    ui.label(if row["sys_ip"].is_string(){"OK"}else{"—"});
                                    for key in ["tcp_time_ms","tls_time_ms"]{
                                        ui.label(row[key].as_f64().map(|n|format!("{n:.0} {}",tr("мс"))).unwrap_or_else(||"—".into()));
                                    }
                                    ui.label(row["status_code"].as_u64().map(|n|n.to_string()).unwrap_or_else(||"—".into()));
                                    let verdict=row["verdict"].as_str().unwrap_or("?");
                                    ui.colored_label(if verdict=="OK"{mint()}else{error_color()},verdict).on_hover_text(row["confidence"].as_str().unwrap_or(""));
                                    ui.end_row();
                                }
                            });
                        });
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
#[cfg(windows)]
    fn rank_strategies(){
        let base=|discord,youtube|Some(ControlSample{discord,youtube,discord_error:String::new(),youtube_error:String::new()});
        let sample=|d,y|Score{before:base(0,0),after:base(0,0),name:"test".into(),discord:d,youtube:y,discord_error:String::new(),youtube_error:String::new()};
        assert!(best(&[sample(0,0)]).is_none());
        let rows=[sample(0,8),sample(190,50),sample(60,80)];
        assert_eq!(best(&rows).unwrap().discord,60);
        let old:Score=serde_json::from_str(r#"{"discord":0,"youtube":180,"name":"general"}"#).unwrap();
        assert!(best(&[old]).is_none());
        let mut both=sample(180,188);
        both.before=base(193,194);both.after=base(192,190);
        assert!(best(std::slice::from_ref(&both)).is_none());
        both.before=base(0,194);
        assert!(best(std::slice::from_ref(&both)).is_none());
        both.after=base(0,190);
        assert!(best(&[both,sample(12,0)]).is_some_and(|s|s.discord==180));
        assert_ne!(outcome(0,"curl 28"),outcome(0,"HTTP 403"));
    }
    #[test]
    fn diagnostic_sites(){
        assert_eq!(urls("example.org, https://example.org\nhttps://example.net").unwrap().len(),2);
        for bad in ["","file:///test","https://u:pw@example.org","--flag:88","https://example.org/?token=a"]{assert!(urls(bad).is_err())}
    }
    #[test]
#[cfg(windows)]
    fn render_both_screens(){
        let ctx=egui::Context::default();
        let mut tools=Tools{open:true,..Default::default()};
        let client=Client{
            adapters:Default::default(),directory:Ok(std::path::PathBuf::new()),
            profiles:Default::default(), draft:Default::default(),local_port:"1080".into(),
            password:String::new(),tunnel:None,active_profile:None,disconnecting:None,
            notices:Vec::new(),confirming_delete:false,editing:false,keep_selection_on_insert:None
        };
        for (page,mode,label) in [(1,0,"Установить Zapret"),(2,0,"Проверить мою сеть"),(2,1,"Проверить сайты"),(2,2,"Проверить доступность")] {
            tools.page=page;tools.mode=mode;
            let frame=ctx.run(egui::RawInput::default(),|ctx|{
                egui::CentralPanel::default().show(ctx,|ui|tools.paint(ui,&client));
            });
            assert!(frame.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text==label)),"{label}");
        }
    }
    #[test]
    fn single_port(){
        let l=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        assert!(reach("127.0.0.1".into(),l.local_addr().unwrap().port()).unwrap().reachable.unwrap().is_some());
    }
}
