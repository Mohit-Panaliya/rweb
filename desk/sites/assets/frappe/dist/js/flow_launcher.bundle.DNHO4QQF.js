(()=>{var r=new Map;function w(a,e,t={}){let i=I(e);if(typeof t.resolve!="function")throw new Error("mountIsland: no resolve(name) given");b(i);let s={name:a,resolve:t.resolve,host:t.host||{},props:{...t.props||{}},url:null,handle:null,loading:!1,cancelled:!1};r.set(i,s);let n={update:o=>{s.props={...s.props,...o},s.handle?.update(o)},unmount:()=>{r.get(i)===s&&b(i)},ready:null};return n.ready=E(i,s).then(()=>n,o=>{if(s.cancelled)return n;throw o}),n}function b(a){let e=a&&a.jquery?a[0]:a,t=r.get(e);t&&(r.delete(e),t.cancelled=!0,t.handle?.unmount(),t.handle=null)}async function E(a,e){e.loading=!0;try{let t=await e.resolve(e.name);if(e.cancelled)return;t.css&&S(t.css);let i=await import(t.js);if(e.cancelled)return;if(typeof i.mount!="function")throw new Error(`Island "${e.name}" (${t.js}) does not export mount()`);e.handle?.unmount(),e.handle=null;let s=e.props,n=await i.mount(a,{host:e.host,props:s,styles:t.css?[t.css]:[]});if(e.cancelled)return n.unmount();e.handle=n,e.url=t.js,e.props!==s&&n.update(e.props)}finally{e.loading=!1}}function S(a){if(document.head.querySelector(`link[rel="preload"][href="${CSS.escape(a)}"]`))return;let e=document.createElement("link");e.rel="preload",e.as="fetch",e.crossOrigin="anonymous",e.href=a,document.head.append(e)}function I(a){let e=a&&a.jquery?a[0]:a;if(!e||!e.appendChild)throw new Error("island: mount target is not an element");return e}var x="flow_launcher",L="frappe.flow.chat",l=document.currentScript,T=420,h=320,_=880,$=640,f=200,z=location.pathname.startsWith("/desk")?1035:45,u=class{constructor(){this.state=D(),this.make(),this.bind(),this.place(),this.state.open?this.open({focus:!1,slide:!1}):q()}make(){this.host=document.createElement("flow-launcher");let e=this.host.attachShadow({mode:"open"});e.innerHTML=`<style>${N}</style>
			<div class="panel" role="dialog" aria-label="Flow" inert>
				<div class="window"><slot></slot>${j}${M}</div>
				<div class="shield"></div>
				<div class="edge"></div>
			</div>`,this.panel=e.querySelector(".panel"),this.chat=document.createElement("div"),this.chat.inert=!0,this.host.append(this.chat),document.body.append(this.host);let t=document.createElement("style");t.textContent=P,document.head.append(t),A(document.documentElement,()=>this.sync_theme())}bind(){window.addEventListener("keydown",e=>this.toggle_by_key(e),!0),document.addEventListener("click",e=>{e.target.closest?.("[data-flow-toggle]")&&this.toggle()}),document.addEventListener("focusin",e=>{this.host.contains(e.target)&&!this.host.contains(e.relatedTarget)&&(this.page_focus=e.relatedTarget)}),this.panel.querySelector(".edge").addEventListener("pointerdown",e=>this.resize_panel(e)),this.panel.querySelector(".reload").addEventListener("click",()=>location.reload()),this.panel.querySelector(".close").addEventListener("click",()=>this.minimize());for(let e of["dragover","drop"])this.panel.addEventListener(e,t=>{t.defaultPrevented||!t.dataTransfer?.types.includes("Files")||(t.preventDefault(),t.dataTransfer.dropEffect="none")});window.addEventListener("resize",()=>this.place()),window.addEventListener("pagehide",()=>this.save())}open({focus:e=!0,slide:t=!0}={}){t&&this.slide(),this.state.open=!0,this.island||this.make_island(),this.panel.inert=this.chat.inert=!1,this.place(),this.save(),e&&this.island.ready.then(()=>this.focus_chat(),()=>this.panel.querySelector(".reload").focus())}focus_chat(){if(!this.state.open)return;let e=this.chat.querySelector(".frappe-island")?.shadowRoot;(this.chat_focus?.isConnected?this.chat_focus:e?.querySelector("[contenteditable=true], textarea"))?.focus({preventScroll:!0})}minimize(){let e=this.host.contains(document.activeElement);this.chat_focus=e?v():null,this.slide(),this.state.open=!1,this.panel.inert=this.chat.inert=!0,this.squeeze(),e&&this.focus_page(),this.save()}focus_page(){v()?.blur(),this.page_focus?.isConnected&&this.page_focus.focus({preventScroll:!0})}toggle(){this.state.open?this.minimize():this.open()}open_at(e){if(e&&(this.asked=e,this.state.path=`/s/${e}`,this.island?.update({path:this.state.path,asked:e})),!this.state.open)return this.open();this.save(),this.focus_chat()}toggle_by_key(e){let t=e.composedPath();!C(e)||t[0].isContentEditable&&!t.includes(this.host)||(e.preventDefault(),e.stopPropagation(),this.toggle())}make_island(){let e=!!window.frappe?.set_route;this.island=w(L,this.chat,{resolve:async()=>(await window.frappe?._translations_loaded,{js:l.dataset.island,css:l.dataset.islandCss}),host:{locale:window.frappe?.boot?.lang||document.documentElement.lang||"en",user:window.frappe?.session?.user||null,base_url:location.origin,navigate:t=>e?frappe.set_route(t):location.assign(t)},props:{panel:e?"desk":"app",path:this.state.path,asked:this.asked,onClose:()=>this.minimize(),onNavigate:t=>{this.state.path=t,this.save()}}}),this.island.ready.then(()=>this.host.toggleAttribute("data-ready",!0),t=>{this.host.toggleAttribute("data-failed",!0),console.error("Flow could not start",t)})}sync_theme(){let e=document.documentElement.getAttribute("data-theme");e!=="light"&&e!=="dark"||(this.host.dataset.theme=e)}place(){if(!this.island)return;let e=this.dock_width(),t={left:innerWidth-e,top:0,width:e,height:innerHeight};for(let[i,s]of Object.entries(t))this.panel.style.setProperty(`--${i}`,`${s}px`);this.squeeze()}squeeze(){let e=this.dock_width(),t=this.state.open&&innerWidth-e>=_,i=document.documentElement;i.style.setProperty("--flow-dock-width",t?`${e}px`:""),i.toggleAttribute("data-flow-docked",t)}slide(){let e=document.documentElement;e.toggleAttribute("data-flow-sliding",!0),this.host.toggleAttribute("data-sliding",!0),clearTimeout(this.slide_timer),this.slide_timer=setTimeout(()=>{e.removeAttribute("data-flow-sliding"),this.host.removeAttribute("data-sliding")},f+50)}resize_panel(e){let t=this.dock_width(),i=e.clientX;this.track(e,s=>{let n=i-s.clientX;this.state.width=k(t+n,h,y()),this.place()},s=>{s&&this.save()})}track(e,t,i){if(e.button!==0)return;e.preventDefault();let s=e.currentTarget,[n,o]=[e.clientX,e.clientY],d=!1,g=c=>{d||(d=Math.hypot(c.clientX-n,c.clientY-o)>3),d&&t(c)},m=()=>{s.removeEventListener("pointermove",g),s.removeEventListener("lostpointercapture",m),this.panel.classList.remove("busy"),i(d)};s.setPointerCapture(e.pointerId),s.addEventListener("pointermove",g),s.addEventListener("lostpointercapture",m),this.panel.classList.add("busy")}dock_width(){return k(this.state.width||T,h,y())}save(){try{localStorage.setItem(x,JSON.stringify(this.state))}catch{}}};function q(){let a=window.requestIdleCallback||(t=>setTimeout(t,2e3)),e=()=>{for(let t of[l.dataset.island,l.dataset.islandCss]){if(!t)continue;let i=document.createElement("link");Object.assign(i,{rel:"prefetch",href:t}),document.head.append(i)}};document.readyState==="complete"?a(e):window.addEventListener("load",()=>a(e),{once:!0})}function C(a){return!(a.metaKey||a.ctrlKey)||a.altKey||a.shiftKey?!1:/^[!-~]$/.test(a.key)?a.key.toLowerCase()==="i":a.code==="KeyI"}function v(){let a=document.activeElement;for(;a?.shadowRoot?.activeElement;)a=a.shadowRoot.activeElement;return a}function A(a,e){e(),new MutationObserver(e).observe(a,{attributes:!0,attributeFilter:["data-theme"]})}function y(){return Math.max(h,innerWidth-_)}function k(a,e,t){return Math.min(Math.max(a,e),t)}function D(){try{return JSON.parse(localStorage.getItem(x))||{}}catch{return{}}}var j=`<div class="skeleton" aria-hidden="true">
	<div class="bar"><i style="width: 40%"></i><b></b><b></b><b></b></div>
	<div class="composer"><i style="width: 25%"></i></div>
</div>`,M=`<div class="failed" role="alert">
	<p>Flow could not start.</p>
	<div><button class="reload">Reload page</button><button class="close">Close</button></div>
</div>`,p=`${f}ms cubic-bezier(0.2, 0, 0, 1)`,P=`@media screen {
	html[data-flow-docked] { margin-right: var(--flow-dock-width); }
}
html:is([data-flow-docked], [data-flow-sliding]) .w-screen { width: 100%; }
@media (prefers-reduced-motion: no-preference) {
	html[data-flow-sliding] { transition: margin-right ${p}; }
}`,N=`
/* var(--*) are the page's design tokens; the fallbacks serve apps that lack them */
/* a modal overlay in the chat (a menu, a dialog) turns the page's pointer events off; the panel
   follows the page, as the chat's own layer turns them back on */
:host { all: initial; pointer-events: inherit; }
@media print { :host { display: none; } }
.panel { position: fixed; z-index: ${z}; box-sizing: border-box; }
.panel { left: var(--left); top: var(--top); width: var(--width); height: var(--height); }
.panel[inert] { visibility: hidden; transform: translateX(100%); }
/* closing, it stays in view until it is out */
@media (prefers-reduced-motion: no-preference) {
	:host([data-sliding]) .panel { transition: transform ${p}; }
	:host([data-sliding]) .panel[inert] { transition: transform ${p}, visibility 0s ${f}ms; }
}
.window {
	background: var(--surface-base, #fff);
	color: var(--ink-gray-9, #0f0f0f);
	border: 1px solid var(--outline-elevation-2, rgba(128, 128, 128, 0.25));
	border-radius: var(--radius-6, 12px);
	box-shadow: var(--elevation-md, 0 0 1.5px rgba(0, 0, 0, 0.15), 0 0 6px 2px rgba(0, 0, 0, 0.04), 0 6px 12px -2px rgba(0, 0, 0, 0.08));
	font: var(--font-weight-medium, 500) var(--text-sm, 13px)/1 InterVariable, Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
}
:host([data-theme="dark"]) .window {
	background: var(--surface-base, #171717);
	color: var(--ink-gray-9, #f8f8f8);
}
/* flat beside the page, as Desk's sidebar is: a line on the edge toward the page, which the grip
   sticks out of to be easy to grab */
.window {
	display: flex;
	flex-direction: column;
	box-sizing: border-box;
	width: 100%;
	height: 100%;
	overflow: hidden;
	border-width: 0 0 0 1px;
	border-color: var(--outline-gray-1, rgba(128, 128, 128, 0.2));
	border-radius: 0;
	box-shadow: none;
}
/* the chat's own fixed layers (its toasts, a menu's backdrop, a sub-agent's sheet) place against
   the panel and not the page; its dialogs sit in the top layer, over the page */
.window { position: relative; contain: layout; }
/* after 300 ms, as Desk's island pages: a chat that is quicker never flashes it */
.skeleton { position: absolute; inset: 0; display: flex; flex-direction: column; justify-content: space-between; }
.panel:not([inert]) .skeleton { animation: skeleton-in 150ms ease-out 300ms backwards; }
@keyframes skeleton-in { from { opacity: 0; } }
:host([data-ready]) .skeleton { display: none; }
.skeleton i, .skeleton b { display: block; height: 12px; border-radius: 6px; background: var(--skeleton-bg, var(--surface-gray-3, rgba(128, 128, 128, 0.16))); }
.skeleton b { width: 16px; height: 16px; border-radius: 4px; }
.skeleton .bar { display: flex; align-items: center; gap: 16px; height: 48px; padding: 0 12px; box-sizing: border-box; }
.skeleton .bar i { margin-right: auto; }
.skeleton .composer { height: 124px; margin: 20px; padding: 22px 14px; box-sizing: border-box; border-radius: var(--radius-7, 16px); background: var(--surface-gray-1, rgba(128, 128, 128, 0.06)); }
.failed { position: absolute; inset: 0; display: none; flex-direction: column; align-items: center; justify-content: center; gap: 12px; padding: 0 20px; color: var(--ink-gray-6, #7c7c7c); line-height: 1.5; }
.failed p { margin: 0; }
.failed div { display: flex; gap: 8px; }
.failed button { height: 28px; padding: 0 12px; border: 0; border-radius: var(--radius, 8px); font: inherit; cursor: pointer; background: var(--surface-gray-2, rgba(128, 128, 128, 0.12)); color: var(--ink-gray-8, #383838); }
.failed button:hover { background: var(--surface-gray-3, rgba(128, 128, 128, 0.2)); }
.failed .reload { background: var(--surface-gray-9, #171717); color: var(--ink-base, #fff); }
.failed .reload:hover { background: var(--surface-gray-8, #383838); }
:host([data-failed]) .skeleton { display: none; }
:host([data-failed]) .failed { display: flex; }
@media (prefers-reduced-motion: no-preference) {
	.skeleton :is(i, b) { animation: pulse 1.5s ease-in-out infinite; }
}
@keyframes pulse { 50% { opacity: 0.5; } }
::slotted(div) { flex: 1; min-height: 0; }
.shield { position: absolute; inset: 0; display: none; }
.busy .shield { display: block; }
.edge { position: absolute; top: 0; bottom: 0; left: -4px; width: 8px; cursor: ew-resize; touch-action: none; }
@media (max-width: ${$-1}px) {
	.panel { inset: 0; width: auto; height: auto; }
	.window { border-width: 0; }
	.edge { display: none; }
}
`;if(window.top===window){let a=new u;window.flow={toggle:()=>a.toggle(),open:({session:e}={})=>a.open_at(e)}}})();
//# sourceMappingURL=flow_launcher.bundle.DNHO4QQF.js.map
