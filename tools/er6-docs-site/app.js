"use strict";
const book = /*DATA*/{
  "tabs": ["架构总览", "双机实车矩阵", "有线 USB 解析器", "工具链与回滚手册"],
  "architecture": [
    ["01", "系统与编译边界", "Linux 4.4.84 · ARMv7", "Debian 12 sysroot 用于交叉编译。检查产物依赖的 GLIBC_2.34 符号是否能由目标运行库提供，不能用构建环境代替车端验证。"],
    ["02", "分区与写入范围", "/data/hellocar", "根分区 / 只读。程序、日志与备份限定在可写目录 /data/hellocar 内，保留原有权限和目录结构。"],
    ["03", "T-Box 保护红线", "05c6:902d · usb0", "禁止解绑、复位或切换 T-Box，禁止修改 usb0 的地址、路由和驱动。手机链路使用 wwan0，接口归属不明确时停止操作。"]
  ],
  "phones": [
    ["Mate 30 Pro 5G", "HarmonyOS 4.2", "HiCar 14"],
    ["Mate 80", "HarmonyOS NEXT", "HiCar 15"]
  ],
  "checks": [
    ["重复 RTSP 状态行", "收到重复状态行后，会话仍可继续。"],
    ["控制静默刷新", "刷新控制状态，核对前台交互不受打断。"],
    ["3 步麦克风", "按项目原有三步流程核对麦克风链路。"],
    ["双机白名单自由切换", "两台已授权手机可互相切换。"],
    ["第 3 台手机拦截", "白名单外设备不能接入。"]
  ],
  "sequence": [
    ["wwan0", "识别手机接口", "确认接口归属，避开 usb0。"],
    ["4005", "建立业务通道", "ch=6 biz=19"],
    ["4008", "声明有线连接", "usb_connection: true"],
    ["4006/4007", "后续交互", "按会话顺序核对收发记录。"]
  ],
  "tools": [
    ["er6-ops", "运维入口", "核对当前版本、状态与维护范围。"],
    ["er6-usb-wired-ctl", "有线控制", "核对手机 USB 接口和有线链路状态。"],
    ["er6-wired-service", "有线服务", "排查服务生命周期和连接事件。"],
    ["er6-diag-bundle", "诊断归档", "收集诊断信息，分享前移除所有身份与连接信息。"],
    ["er6-carplay-*", "CarPlay 工具组", "按实际安装的子工具核对 CarPlay 状态，星号代表名称前缀匹配。"],
    ["er6-carplay-service", "CarPlay 服务", "从服务日志核对启动、会话建立和退出顺序。"],
    ["er6-audio-lab", "音频分析", "复查脱敏音频记录，定位静音、断续和麦克风切换时点。"],
    ["er6-cockpit-hud", "座舱显示", "对照离线样例检查状态提示和画面布局。"],
    ["er6-log-timeline", "日志时序", "按时间对齐连接、服务和媒体事件，找出首次异常。"],
    ["er6-usb-bench", "USB 模拟", "用合成样例复核有线握手顺序和报文长度。"],
    ["er6-h264-probe", "视频探测", "检查留存的 H.264 码流，定位首帧和关键帧。"],
    ["er6-sw-keys", "方向盘按键", "对照按键事件记录检查按下、释放与动作映射。"],
    ["er6-preflight", "上车前检查", "核对备份清单和接口归属，隔离条件不明时停止。"],
    ["er6-field-kit", "现场预览", "默认用 -DryRun 预览操作范围，供车主逐项确认。"],
    ["er6-verify-all", "总回归", "汇总离线测试结果，按失败项回查对应记录。"],
    ["er6-release-kit", "发布检查", "复核默认隐私门禁覆盖范围和 ARM32 ELF 产物清单。"],
    ["er6-docs-site", "离线手册", "本地查阅工程边界、测试记录与回滚步骤。"]
  ],
  "task_index": [
    ["版本不符", "er6-ops", "比对 v26 基线与候选版本记录。"],
    ["接口不明", "er6-preflight", "检查手机与 T-Box 的接口是否分离。"],
    ["插线无响应", "er6-usb-wired-ctl", "先查记录中是否出现 wwan0。"],
    ["握手中断", "er6-usb-bench", "对照样例查找 4005 之后缺失的事件。"],
    ["有线状态缺失", "er6-wired-service", "检查 4008 中的有线声明。"],
    ["频繁断开", "er6-log-timeline", "对齐断开前后的服务与设备事件。"],
    ["点亮后黑屏", "er6-h264-probe", "核对首个可解码关键帧的时间。"],
    ["画面正常无声", "er6-audio-lab", "比对静音前后的音频记录。"],
    ["按键重复", "er6-sw-keys", "检查一次操作是否对应多次按下。"],
    ["回传前检查", "er6-diag-bundle", "逐项检查归档内容是否已脱敏。"],
    ["回滚后复核", "er6-carplay-service", "比对恢复前后的会话启动记录。"]
  ],
  "regression_summary": [
    ["12 项", "er6-verify-all", "离线总回归，覆盖模拟与 QEMU 验证。"],
    ["20 个目录", "er6-release-kit", "默认隐私门禁的扫描范围，分享前仍须人工复核。"],
    ["23 个 ARM32 ELF", "er6-release-kit", "发布产物清单，数量不代表车端运行结果。"]
  ],
  "field_card": [
    ["预览操作", "用 er6-field-kit 默认 -DryRun 预览 p2.8-candidate 有线点亮流程，列明影响、备份及恢复条件。"],
    ["核对备份与隔离", "用 er6-preflight 核对 v26-before-p1 备份完整可恢复，确认手机 wwan0 与 T-Box 的 usb0 隔离。任一项不明即停止。"],
    ["确认有线点亮", "关闭手机 Wi-Fi，将手机接入前排左 USB 口。核对 4008 中的 usb_connection: true，并目视确认车机显示投屏画面。"],
    ["回传与分析", "仅回传经人工核验的脱敏日志。用 er6-log-timeline 对齐事件，用 er6-h264-probe 和 er6-audio-lab 离线分析视频与音频记录。"]
  ],
  "backup": "/data/hellocar/backups/v26-before-p1/",
  "rollback": [
    "先列明停服影响、恢复范围和失败处理方式，取得车主逐项确认。核验 v26 备份的清单、完整性和可用空间，缺项即停止。",
    "保存 p2.8-candidate 当前文件、权限、配置和运行状态，校验新备份可恢复。按已确认的运维流程停用受影响的投屏服务。",
    "按清单将 v26 文件和权限恢复到 /data/hellocar 对应位置。保留备份目录，不覆盖整个数据分区，不操作 T-Box。",
    "按原启动顺序恢复服务，逐项核对版本、进程、日志、双机连接、麦克风与 CarPlay。失败时停止测试，按预案恢复刚保存的版本并复查。"
  ]
}/*END*/;
const byId = id => document.getElementById(id);
const tabs = [...document.querySelectorAll('[role="tab"]')];
function selectTab(index) {
  tabs.forEach((tab,i) => {
    tab.setAttribute("aria-selected", String(i===index));
    tab.tabIndex = i===index ? 0 : -1;
    byId(tab.getAttribute("aria-controls")).hidden = i!==index;
  });
}
tabs.forEach((tab,i)=>{
  tab.onclick = ()=>selectTab(i);
  tab.onkeydown = e=>{
    const n = {ArrowLeft:(i+3)%4,ArrowRight:(i+1)%4,Home:0,End:3}[e.key];
    if(Number.isInteger(n)){e.preventDefault();selectTab(n);tabs[n].focus();}
  };
});
selectTab(0);
byId("theme").onclick = ()=>document.documentElement.classList.toggle("light");
function el(tag,...content){
  const node=document.createElement(tag);
  node.append(...content);
  return node;
}
function render(id,items,template){
  byId(id).append(...items.map(row=>template(...row)));
}
render("cards",book.architecture,(num,title,value,text)=>
  el("article",el("small",num),el("h3",title),el("code",value),el("p",text)));
byId("phones").append(el("tr",el("th","验证项"),...book.phones.map(([name,os,ver])=>
  el("th",name,el("span",os+" · "+ver)))));
render("phones",book.checks,(name,desc)=>
  el("tr",el("td",name,el("span",desc)),...book.phones.map(()=>el("td","✓ 已验"))));
render("tools",book.tools,(cmd,title,text)=>el("div",el("code",cmd)," · "+title,el("p",text)));
render("tasks",book.task_index,(title,cmd,text)=>el("div",title+" · ",el("code",cmd),el("p",text)));
render("regression",book.regression_summary,(count,cmd,text)=>
  el("article",el("h3",count),el("code",cmd),el("p",text)));
render("fieldcard",book.field_card,(title,text)=>el("li",el("b",title),text));
byId("backup").textContent=book.backup;
byId("steps").append(...book.rollback.map(text=>el("li",text)));
render("flow",book.sequence,(stage,title,note)=>el("article",el("code",stage),el("b",title),el("p",note)));

/* 合成示例，长度仅供演示。 */
const packet = new Uint8Array(99);
const fields = [];
function field(name,size,description){
  const start=fields.reduce((n,f)=>n+f.size,0);
  fields.push({name,start,size,description});
  return start;
}
field("HiCarNearbyHead",16,"小端 LE · 多字节整数低位在前。头内成员边界未提供。");
[4,8,6,12,8,16,5,8].forEach((length,tag)=>{
  const start=field("TLV "+tag,length+2,"T 和 L 各 1 B，无字节序。V 为占位字节，类型待核验。");
  packet[start]=tag;
  packet[start+1]=length;
  packet.fill(0xaa,start+2,start+2+length);
});
const hex=n=>n.toString(16).toUpperCase().padStart(2,"0");
const grid=byId("hex");
const cells=[];
const buttons=[];
function inspect(i,offset=fields[i].start){
  const {name,start,size,description}=fields[i];
  const end=start+size-1;
  const part=i===0?"头部":offset===start?"T · 标签":offset===start+1?"L · 长度":"V · 值";
  const detail=byId("detail");
  detail.textContent="";
  detail.append(el("b",`${name} · ${size} B`),el("code",`偏移 ${start}–${end} / 0x${hex(start)}–0x${hex(end)}`),
    el("p",`当前字节 +${offset} · ${part} · 0x${hex(packet[offset])}`));
  if(i) detail.append(el("p",`T @${start} · L @${start+1} · V @${start+2}–${end}（${size-2} B）`));
  detail.append(el("p",description));
  cells.forEach((cell,j)=>cell.classList.toggle("active",j>=start&&j<=end));
  buttons.forEach((button,j)=>{button.classList.toggle("active",j===i);button.setAttribute("aria-pressed",String(j===i));});
}
function makeButton(parent,label,click){
  const button=document.createElement("button");
  button.textContent=label;
  button.onclick=click;
  parent.append(button);
  return button;
}
fields.forEach(({name,start,size},i)=>{
  buttons.push(makeButton(byId("fields"),name,()=>inspect(i)));
  for(let j=start;j<start+size;j++){
    const cell=makeButton(grid,hex(packet[j]),()=>inspect(i,j));
    cell.title=name+" · +"+j;
    cell.setAttribute("aria-label",cell.title+" · "+hex(packet[j]));
    cell.classList.toggle("alt",i%2===0);
    cells.push(cell);
  }
});
const narrow=matchMedia("(max-width:740px)");
function rows(){
  grid.querySelectorAll("span").forEach(el=>el.remove());
  cells.forEach((cell,i)=>{
    if(i%(narrow.matches?8:16)===0){
      const label=document.createElement("span");
      label.textContent=hex(i);
      cell.before(label);
    }
  });
}
narrow.addEventListener("change",rows);
rows();
inspect(0);
