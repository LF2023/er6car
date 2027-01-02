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
    ["er6-carplay-*", "CarPlay 工具组", "按实际安装的子工具核对 CarPlay 状态，星号代表名称前缀匹配。"]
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
function render(id,rows,template){
  byId(id).innerHTML=rows.map(row=>template(...row)).join("");
}
render("cards",book.architecture,(num,title,value,text)=>
  `<article><small>${num}</small><h3>${title}</h3><code>${value}</code><p>${text}</p></article>`);
byId("phones").innerHTML="<tr><th>验证项</th>"+book.phones.map(([name,os,ver])=>
  `<th>${name}<span>${os} · ${ver}</span></th>`).join("")+"</tr>"+
  book.checks.map(([name,desc])=>`<tr><td>${name}<span>${desc}</span></td><td>✓ 已验</td><td>✓ 已验</td></tr>`).join("");
render("tools",book.tools,(cmd,title,text)=>`<div><code>${cmd}</code> · ${title}<p>${text}</p></div>`);
byId("backup").textContent=book.backup;
byId("steps").innerHTML=book.rollback.map(text=>`<li>${text}</li>`).join("");
render("flow",book.sequence,(stage,title,note)=>`<article><code>${stage}</code><b>${title}</b><p>${note}</p></article>`);

// Synthetic only. The descriptor lengths are illustrative, not a wire specification.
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
  byId("detail").innerHTML=`<b>${name} · ${size} B</b><code>偏移 ${start}–${end} / 0x${hex(start)}–0x${hex(end)}</code>
    <p>当前字节 +${offset} · ${part} · 0x${hex(packet[offset])}</p>
    ${i?`<p>T @${start} · L @${start+1} · V @${start+2}–${end}（${size-2} B）</p>`:""}
    <p>${description}</p>`;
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
