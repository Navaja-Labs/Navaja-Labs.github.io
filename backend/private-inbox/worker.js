const ORIGIN = "https://navaja-labs.github.io";
const REPO = "Navaja-Labs/Private-Inbox";
const json = (data, status=200) => new Response(JSON.stringify(data), {status, headers: {"Content-Type":"application/json","Access-Control-Allow-Origin":ORIGIN,"Access-Control-Allow-Methods":"POST, OPTIONS","Access-Control-Allow-Headers":"Content-Type","Vary":"Origin"}});
export default {
  async fetch(request, env) {
    if (request.headers.get("Origin") !== ORIGIN) return json({error:"Origin not allowed"},403);
    if (request.method === "OPTIONS") return new Response(null,{headers:{"Access-Control-Allow-Origin":ORIGIN,"Access-Control-Allow-Methods":"POST, OPTIONS","Access-Control-Allow-Headers":"Content-Type","Vary":"Origin"}});
    if (request.method !== "POST") return json({error:"Method not allowed"},405);
    let data; try { data=await request.json(); } catch { return json({error:"Invalid request"},400); }
    if (data.website) return json({ok:true});
    const name=String(data.name||"").trim().slice(0,100), email=String(data.email||"").trim().slice(0,254), subject=String(data.subject||"").trim().slice(0,160), message=String(data.message||"").trim().slice(0,5000);
    if (!name||!subject||!message||!/^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$/.test(email)) return json({error:"Complete all fields with a valid email."},400);
    const body=["Private message submitted through the Navaja Labs website.","","- **Name:** "+name,"- **Reply email:** "+email,"- **Received:** "+new Date().toISOString(),"","## Message",message.replace(/\\r/g,"")].join("\\n");
    const gh=await fetch("https://api.github.com/repos/"+REPO+"/issues",{method:"POST",headers:{"Authorization":"Bearer "+env.GITHUB_TOKEN,"Accept":"application/vnd.github+json","X-GitHub-Api-Version":"2022-11-28","User-Agent":"Navaja-Labs-Private-Inbox"},body:JSON.stringify({title:"[Private message] "+subject,body,labels:["private-message"]})});
    if(!gh.ok) return json({error:"The message could not be saved. Try again later."},502);
    return json({ok:true});
  }
};