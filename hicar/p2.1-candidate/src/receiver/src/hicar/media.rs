//! RTP/ADTS, clock mapping, PES assembly and unencrypted UIBC event bodies.
use super::Result;
use std::collections::BTreeMap;

const RATES:[u32;13]=[96000,88200,64000,48000,44100,32000,24000,22050,16000,12000,11025,8000,7350];
#[derive(Clone)]
pub struct Aac {pub data:Vec<u8>,pub rate:u32,pub channels:u8,pub samples:u32}
pub fn adts(data:&[u8])->Result<Vec<Aac>>{
    let mut offset=0;let mut out=Vec::new();
    while offset<data.len(){
        let h=data.get(offset..offset+7).ok_or("truncated ADTS header")?;
        if h[0]!=255||h[1]&0xf6!=0xf0{return Err("invalid ADTS header".into());}
        let rate=(h[2]>>2&15) as usize;let channels=(h[2]&1)<<2|h[3]>>6;
        let n=((h[3] as usize&3)<<11)|(h[4] as usize)<<3|(h[5] as usize)>>5;
        let header=if h[1]&1!=0{7}else{9};
        if rate>=RATES.len()||!matches!(channels,1|2)||n<=header||n>8191||n>data.len()-offset{return Err("unsupported or truncated ADTS frame".into());}
        out.push(Aac{data:data[offset..offset+n].to_vec(),rate:RATES[rate],channels,samples:1024*((h[6]&3) as u32+1)});offset+=n;
    }
    if out.is_empty(){return Err("empty AAC payload".into());}Ok(out)
}
pub struct Rtp {pub sequence:u16,pub timestamp:u32,pub stream:u32,pub frames:Vec<Aac>}
impl Rtp{
    pub fn lane(&self)->u32{self.stream&0xfff}
    pub fn usage(&self)->u32{(self.stream>>16)|((self.stream&0xc000)<<2)}
    pub fn call_with_mode(&self,multi_bus:bool)->bool{
        matches!(self.usage(),2|3)||self.lane()==1006||(!multi_bus&&self.lane()==1000&&self.usage()==0)
    }
    pub fn call(&self)->bool{self.call_with_mode(false)}
    pub fn is_navigation_or_prompt(&self,multi_bus:bool)->bool{
        matches!(self.usage(),12|13|11|5)||(multi_bus&&self.lane()==1000&&!matches!(self.usage(),2|3|6))
    }
}
#[test]fn native_stream_and_usage_distinguish_voip_from_navigation_and_assistant(){
    let packet=|stream|Rtp{sequence:0,timestamp:0,stream,frames:vec![]};
    assert!(packet(1000).call());assert!(packet(1006).call());assert!(packet((2<<16)|1003).call());
    for stream in [1003,1009,(12<<16)|1003,(13<<16)|1003]{assert!(!packet(stream).call());}
}
fn strip_audio_framing(payload:&[u8],stream:u32)->Result<(Vec<Aac>,u32)>{
    if let Ok(frames)=adts(payload){return Ok((frames,stream));}
    if payload.len()>=12+7{
        let body_len=u16::from_be_bytes([payload[10],payload[11]]) as usize;
        if body_len>0&&payload.len()==12+body_len+4{
            if let Ok(frames)=adts(&payload[12..12+body_len]){
                let trailer=u32::from_le_bytes(payload[12+body_len..].try_into().unwrap());
                let lane=(1000u32.wrapping_add(trailer))&0x0fff;
                return Ok((frames,(stream&!0xfff)|lane));
            }
        }
        if body_len>0&&payload.len()==12+body_len{
            if let Ok(frames)=adts(&payload[12..12+body_len]){return Ok((frames,stream));}
        }
        if payload.len()>=12+7+4{
            if let Ok(frames)=adts(&payload[12..payload.len()-4]){
                let trailer=u32::from_le_bytes(payload[payload.len()-4..].try_into().unwrap());
                let lane=(1000u32.wrapping_add(trailer))&0x0fff;
                return Ok((frames,(stream&!0xfff)|lane));
            }
        }
        if let Ok(frames)=adts(&payload[12..]){return Ok((frames,stream));}
    }
    Err("invalid audio ADTS payload".into())
}
pub fn rtp(data:&[u8])->Result<Rtp>{
    if data.len()<12||data[0]>>6!=2||data[1]&127!=96{return Err("invalid audio RTP header".into());}
    let mut offset=12+4*(data[0]&15) as usize;let mut end=data.len();
    if offset>end{return Err("truncated RTP CSRC".into());}
    if data[0]&16!=0 {
        let ext=data.get(offset..offset+4).ok_or("truncated RTP extension")?;
        offset+=4+4*u16::from_be_bytes([ext[2],ext[3]]) as usize;
    }
    if data[0]&32!=0{let pad=data[end-1] as usize;if pad==0||offset>end||pad>end-offset{return Err("invalid RTP padding".into());}end-=pad;}
    if offset>=end{return Err("empty RTP payload".into());}
    let raw_stream=u32::from_be_bytes(data[8..12].try_into().unwrap());
    let (frames,stream)=strip_audio_framing(&data[offset..end],raw_stream)?;
    Ok(Rtp{sequence:u16::from_be_bytes([data[2],data[3]]),timestamp:u32::from_be_bytes(data[4..8].try_into().unwrap()),
        stream,frames})
}
struct Stream {expected:u16,pending:BTreeMap<u16,(u32,u32,bool,Vec<Aac>)>,timestamp:Option<u32>,sample_offset:u64,rate:Option<u32>}
pub struct AudioFrame {pub usage:u32,pub nav:bool,pub aac:Aac,pub timestamp:u32,pub stream:u32,pub sample_offset:u64}
pub struct Audio {multi_bus:bool,streams:BTreeMap<u32,Stream>,pub frames:u64,pub packets:u64,pub samples:u64,pub lost:u64,pub duplicates:u64}
impl Audio {
    pub fn new()->Self{Self{multi_bus:false,streams:BTreeMap::new(),frames:0,packets:0,samples:0,lost:0,duplicates:0}}
    pub fn set_multi_bus(&mut self,multi_bus:bool){self.multi_bus=multi_bus;}
    pub fn receive(&mut self,data:&[u8])->Result<Vec<AudioFrame>>{
        self.receive_packet(rtp(data)?)
    }
    pub fn receive_packet(&mut self,packet:Rtp)->Result<Vec<AudioFrame>>{
        let id=packet.lane();
        if !self.streams.contains_key(&id){
            if self.streams.len()>=8{return Err("too many RTP sources".into());}
            self.streams.insert(id,Stream{expected:packet.sequence,pending:BTreeMap::new(),timestamp:None,sample_offset:0,rate:None});
        }
        let state=self.streams.get_mut(&id).unwrap();let distance=packet.sequence.wrapping_sub(state.expected);
        if distance>=32768||state.pending.contains_key(&packet.sequence){self.duplicates+=1;return Ok(vec![]);}
        if distance>16{self.lost+=distance as u64;state.expected=packet.sequence;state.pending.clear();}
        state.pending.insert(packet.sequence,(packet.timestamp,packet.usage(),packet.is_navigation_or_prompt(self.multi_bus),packet.frames));
        if state.pending.len()>=8&&!state.pending.contains_key(&state.expected){
            let nearest=*state.pending.keys().min_by_key(|n|n.wrapping_sub(state.expected)).unwrap();
            self.lost+=nearest.wrapping_sub(state.expected) as u64;state.expected=nearest;
        }
        let mut out=Vec::new();
        while let Some((timestamp,usage,nav,frames))=state.pending.remove(&state.expected){
            self.packets+=1;
            for aac in frames {
                if state.timestamp!=Some(timestamp)||state.rate!=Some(aac.rate){state.timestamp=Some(timestamp);state.rate=Some(aac.rate);state.sample_offset=0;}
                self.frames+=1;self.samples+=aac.samples as u64;
                let samples=aac.samples;
                out.push(AudioFrame{usage,nav,aac,timestamp,stream:id,sample_offset:state.sample_offset});state.sample_offset+=samples as u64;
            }state.expected=state.expected.wrapping_add(1);
        }Ok(out)
    }
}

pub fn local_rtp_time(timestamp:u32,now:u64,offset:i64,updated:u64)->Option<u64>{
    if now.saturating_sub(updated)>60_000_000{return None;}
    let peer=((now as i128+offset as i128)*90000).div_euclid(1000000);
    let delta=timestamp.wrapping_sub(peer as u32) as i32 as i128;
    ((peer+delta)*1000000).div_euclid(90000).checked_sub(offset as i128)?.try_into().ok()
}
pub fn touch(x:u16,y:u16,action:u8,elapsed:u32)->Result<Vec<u8>>{
    if x>=super::SCREEN_WIDTH as u16||y>=super::SCREEN_HEIGHT as u16||action>2{return Err("invalid negotiated touch".into());}
    let mut out=vec![action,0,11,1,0];out.extend(x.to_be_bytes());out.extend(y.to_be_bytes());out.extend(elapsed.to_be_bytes());out.push(0);Ok(out)
}
pub fn touch_multi(contacts:&[(u8,u16,u16)],action:u8)->Result<Vec<u8>>{
    let n=contacts.len();
    if !(1..=5).contains(&n)||action>2||(action==1&&n!=1)||contacts.iter().any(|&(_,x,y)|x>=super::SCREEN_WIDTH as u16||y>=super::SCREEN_HEIGHT as u16){return Err("invalid multi-touch".into());}
    let pad=(4+5*n)%2;let len=((1+5*n+pad) as u16).to_be_bytes();
    let mut out=vec![action,len[0],len[1],n as u8];
    for &(id,x,y) in contacts{out.push(id);out.extend(x.to_be_bytes());out.extend(y.to_be_bytes());}
    if pad==1{out.push(0);}Ok(out)
}
pub fn key(name:&str,down:bool)->Result<Vec<u8>>{
    let code:u16=match name{"up"=>19,"down"=>20,"left"=>21,"right"=>22,"enter"=>23,"back"=>4,"home"=>3,"play_pause"=>85,"next"=>87,"previous"=>88,"call"=>5,"voice"=>231,"end_call"=>6,"play"=>126,"pause"=>127,"mic_mute"=>91,_=>return Err("unsupported input key".into())};
    let mut out=vec![if down{3}else{4},0,9,0];out.extend(code.to_be_bytes());out.extend([0;6]);Ok(out)
}

pub struct Video {pub gaps:u64,resyncing:bool,parts:Vec<u8>,sequence:Option<u16>,timestamp:Option<u32>}
impl Video {
    pub fn new()->Self{Self{gaps:0,resyncing:false,parts:Vec::new(),sequence:None,timestamp:None}}
    pub fn receive(&mut self,data:&[u8])->Result<Option<(u8,u32,Vec<u8>)>>{
        if data.len()<12||data[0]>>6!=2||data[0]&32!=0{return Err("invalid HiSight RTP header".into());}
        let kind=data[1]&127;if !matches!(kind,96..=98){return Err("invalid HiSight RTP type".into());}
        let sequence=u16::from_be_bytes([data[2],data[3]]);let timestamp=u32::from_be_bytes(data[4..8].try_into().unwrap());
        let continuous=self.sequence.is_none_or(|s|s.wrapping_add(1)==sequence||(s==64999&&sequence==0));
        if !continuous||self.timestamp.is_some_and(|t|t!=timestamp){
            if !continuous{self.gaps+=1;self.resyncing=true;}
            self.parts.clear();
        }
        self.sequence=Some(sequence);self.timestamp=Some(timestamp);
        let mut offset=12+4*(data[0]&15) as usize;
        if data[0]&16!=0{if kind==96{let ext=data.get(offset..offset+4).ok_or("truncated HiSight extension")?;offset+=4+u16::from_be_bytes([ext[2],ext[3]]) as usize;}else{offset+=1;}}
        if offset>=data.len()||self.parts.len()+data.len()-offset>2*1024*1024{return Err("invalid HiSight media size".into());}
        if self.resyncing{
            if self.parts.is_empty()&&!data[offset..].starts_with(b"\0\0\x01"){return Ok(None);}
            self.resyncing=false;
        }
        self.parts.extend(&data[offset..]);if data[1]&128==0{return Ok(None);}
        let pes=std::mem::take(&mut self.parts);
        if pes.len()<14||&pes[..3]!=b"\0\0\x01"||!matches!(pes[6],0x84|0x8e){return Err("invalid PES header".into());}
        let size=u16::from_be_bytes([pes[4],pes[5]]) as usize;
        if size!=0&&size+6!=pes.len(){return Err("invalid PES length".into());}
        let offset=if pes[6]==0x8e{
            if pes.len()<15{return Err("truncated PES header".into());}15+pes[8] as usize
        }else{let mut offset=14;if pes[7]&1!=0&&pes[8]!=0{offset+=pes[8] as usize+1;}offset};
        if offset+16>=pes.len(){return Err("truncated encrypted ES".into());}
        Ok(Some((kind,timestamp,pes[offset..].to_vec())))
    }
}

#[cfg(test)]mod tests {
    use super::*;
    fn packet(seq:u16,ssrc:u32)->Vec<u8>{let mut p=vec![128,96];p.extend(seq.to_be_bytes());p.extend(100u32.to_be_bytes());p.extend(ssrc.to_be_bytes());p.extend([255,241,76,128,1,127,252,0,0,0,0]);p}
    #[test]fn multi_bus_usage_and_reordered_frame_flags(){
        for (lane,usage,call,nav) in [(1000,0,false,true),(1000,2,true,false),(1000,3,true,false),(1000,6,false,false),(1008,0,false,false),(1008,12,false,true),(1008,13,false,true),(1008,11,false,true),(1008,5,false,true)]{
            let p=rtp(&packet(1,lane|(usage<<16))).unwrap();
            assert_eq!((p.call_with_mode(true),p.is_navigation_or_prompt(true)),(call,nav));
        }
        assert!(rtp(&packet(1,1000)).unwrap().call_with_mode(false));
        let mut a=Audio::new();a.set_multi_bus(true);a.receive(&packet(1,1008)).unwrap();
        a.receive(&packet(3,1008|(12<<16))).unwrap();let f=a.receive(&packet(2,1008)).unwrap();
        assert_eq!((f[0].usage,f[0].nav,f[1].usage,f[1].nav),(0,false,12,true));
    }
    fn video_packet(seq:u16,marker:bool,body:&[u8])->Vec<u8>{
        let mut p=vec![128,if marker{224}else{96}];p.extend(seq.to_be_bytes());p.extend([0;8]);p.extend(body);p
    }
    #[test]fn video_wrap_and_extended_pes(){
        for seq in [64999,65535]{
            let mut v=Video::new();let mut header=[0;18];header[2]=1;header[6]=0x8e;header[8]=3;
            assert!(v.receive(&video_packet(seq,false,&header)).unwrap().is_none());
            assert_eq!(v.receive(&video_packet(0,true,&[9;17])).unwrap().unwrap().2,[9;17]);assert_eq!(v.gaps,0);
        }
    }
    #[test]fn gap_discards_orphans_until_pes_start(){
        let mut v=Video::new();let mut pes=vec![0;14];pes[2]=1;pes[6]=0x84;
        v.receive(&video_packet(1,false,&pes)).unwrap();
        for seq in [3,4]{assert!(v.receive(&video_packet(seq,true,&[3;20])).unwrap().is_none());}
        pes.extend([7;20]);assert_eq!(v.receive(&video_packet(5,true,&pes)).unwrap().unwrap().2,[7;20]);assert_eq!(v.gaps,1);
    }
    #[test]fn extended_keys_and_touch_padding(){
        for (name,code) in [("end_call",6),("play",126),("pause",127),("mic_mute",91)]{assert_eq!(key(name,true).unwrap()[4..6],[0,code]);}
        let points=[(1,258,515),(2,4,5),(3,6,7)];
        for n in 1..=3{
            let b=touch_multi(&points[..n],2).unwrap();assert_eq!(b.len(),4+5*n+n%2);
            assert_eq!(&b[..9],&[2,0,(b.len()-3) as u8,n as u8,1,1,2,2,3]);
            assert_eq!(b.last(),Some(&[0,5,0][n-1]));
        }
        assert!(touch_multi(&points,1).is_err());assert!(touch_multi(&points[..1],1).is_ok());
        assert!(touch_multi(&[],0).is_err());assert!(touch_multi(&[(0,960,0)],0).is_err());
    }
    #[test]fn usage_bits_reorder_wrap_and_same_timestamp(){
        let mut a=Audio::new();assert_eq!(a.receive(&packet(65535,0x1003eb)).unwrap()[0].sample_offset,0);
        assert!(a.receive(&packet(1,0x103eb)).unwrap().is_empty());let frames=a.receive(&packet(0,0x43eb)).unwrap();
        assert_eq!(frames.len(),2);assert_eq!(frames[0].sample_offset,1024);assert_eq!(frames[1].stream,1003);
        assert!(a.receive(&packet(1,1003)).unwrap().is_empty());assert_eq!((a.frames,a.lost,a.duplicates),(3,0,1));
    }
    #[test]fn invalid_adts_and_padding(){assert!(adts(&[]).is_err());let mut p=packet(0,1);p[0]|=32;*p.last_mut().unwrap()=0;assert!(rtp(&p).is_err());}
    #[test]fn audio_framing_strips_12b_header_and_4b_trailer(){
        let adts_frame=[255u8,241,76,128,1,127,252,0,0,0,0];
        // Pure ADTS fast path keeps stream id untouched.
        let mut pure=vec![128,96,0,1,0,0,0,100,0,0,0x03,0xeb];pure.extend(adts_frame);
        let parsed=rtp(&pure).unwrap();assert_eq!(parsed.stream,1003);assert_eq!(parsed.frames.len(),1);
        // 12B header + ADTS (no trailer), BE16 length at [10..12].
        let mut hdr=[0u8;12];hdr[10..12].copy_from_slice(&(adts_frame.len() as u16).to_be_bytes());
        let mut no_trailer=vec![128,96,0,2,0,0,0,100,0,0,0x03,0xeb];no_trailer.extend(hdr);no_trailer.extend(adts_frame);
        let parsed=rtp(&no_trailer).unwrap();assert_eq!(parsed.stream,1003);assert_eq!(parsed.frames[0].data,adts_frame);
        // 12B header + ADTS + 4B LE trailerBus: 8 -> 1008, 4096 -> 1000, preserving usage bits.
        for (trailer,expected_lane) in [(8u32,1008u32),(4096u32,1000u32)]{
            let mut framed=vec![128,96,0,3,0,0,0,100,0x00,0x02,0x03,0xeb];
            framed.extend(hdr);framed.extend(adts_frame);framed.extend(trailer.to_le_bytes());
            let parsed=rtp(&framed).unwrap();
            assert_eq!(parsed.stream&0xfff,expected_lane);
            assert_eq!(parsed.stream>>16,2);
            assert_eq!(parsed.frames[0].data,adts_frame);
        }
        // Fallback trailer strip when [10..12] is not matching length.
        let mut hdr_no_len=[0u8;12];hdr_no_len[0]=1;
        let mut fallback=vec![128,96,0,4,0,0,0,100,0,0,0,0];
        fallback.extend(hdr_no_len);fallback.extend(adts_frame);fallback.extend(8u32.to_le_bytes());
        let parsed=rtp(&fallback).unwrap();
        assert_eq!(parsed.stream&0xfff,1008);assert_eq!(parsed.frames[0].data,adts_frame);
    }
    #[test]fn clock_wrap_and_input(){let now=900000000000;let offset=123456789;let stamp=(((now+offset)*90000)/1000000) as u32;
        assert!(local_rtp_time(stamp,now,offset as i64,now).unwrap().abs_diff(now)<12);
        assert!(local_rtp_time(stamp,now+60000001,offset as i64,now).is_none());
        assert_eq!(touch(400,240,2,99).unwrap()[0],2);assert_eq!(touch(959,1279,2,99).unwrap()[0],2);assert!(touch(960,1,0,0).is_err());assert!(touch(1,1280,0,0).is_err());assert_eq!(key("enter",false).unwrap()[0],4);
    }
}
