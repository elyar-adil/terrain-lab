const __vite__mapDeps=(i,m=__vite__mapDeps,d=(m.f||(m.f=["./event-5A2Zquv0.js","./three-B_nXbo4n.js","./index-CkcAa4G7.js"])))=>i.map(i=>d[i]);
import{B as Eh,V as ot,C as Lt,M as In,P as Vc,I as Pa,a as Xe,D as ha,R as Qn,F as rp,N as qs,b as it,c as m1,d as p1,e as Zt,G as Aa,S as Jv,f as Yl,g as mt,h as $t,i as ct,j as cp,k as Mu,l as zn,m as Qt,n as jc,o as Rh,p as vu,q as Ea,r as yo,L as tl,s as sa,t as Ra,u as js,O as $v,v as eg,A as tg,w as ag,x as xh,U as ol,W as Fs,H as il,y as Xl,T as ng,z as og,E as Q0,Z as I0,J as v1,K as g1,Q as lg,X as sg,Y as ig,_ as rg,$ as wh,a0 as cg,a1 as ug,a2 as fg,a3 as hg,a4 as dg,a5 as mg,a6 as up,a7 as pg,a8 as vg,a9 as gg,aa as yg,ab as y1,ac as Nh,ad as Ve,ae as xg,af as fp,ag as hp,ah as dp,ai as wg,aj as bg,ak as Mg,al as Sg,am as Tg,an as ru,ao as cu,ap as Cg,aq as _g,ar as Jo,as as zg,at as Ag,au as x1,av as Eg,aw as Rg,ax as Ng,ay as w1,az as Ei,aA as kr,aB as Ur,aC as b1,aD as Dg,aE as kg,aF as Ug,aG as Og,aH as Bg,aI as Hg,aJ as Lg}from"./three-B_nXbo4n.js";(function(){const l=document.createElement("link").relList;if(l&&l.supports&&l.supports("modulepreload"))return;for(const s of document.querySelectorAll('link[rel="modulepreload"]'))c(s);new MutationObserver(s=>{for(const f of s)if(f.type==="childList")for(const h of f.addedNodes)h.tagName==="LINK"&&h.rel==="modulepreload"&&c(h)}).observe(document,{childList:!0,subtree:!0});function r(s){const f={};return s.integrity&&(f.integrity=s.integrity),s.referrerPolicy&&(f.referrerPolicy=s.referrerPolicy),s.crossOrigin==="use-credentials"?f.credentials="include":s.crossOrigin==="anonymous"?f.credentials="omit":f.credentials="same-origin",f}function c(s){if(s.ep)return;s.ep=!0;const f=r(s);fetch(s.href,f)}})();var Qf={exports:{}},Fc={};/**
 * @license React
 * react-jsx-runtime.production.js
 *
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */var M1;function jg(){if(M1)return Fc;M1=1;var o=Symbol.for("react.transitional.element"),l=Symbol.for("react.fragment");function r(c,s,f){var h=null;if(f!==void 0&&(h=""+f),s.key!==void 0&&(h=""+s.key),"key"in s){f={};for(var v in s)v!=="key"&&(f[v]=s[v])}else f=s;return s=f.ref,{$$typeof:o,type:c,key:h,ref:s!==void 0?s:null,props:f}}return Fc.Fragment=l,Fc.jsx=r,Fc.jsxs=r,Fc}var S1;function Fg(){return S1||(S1=1,Qf.exports=jg()),Qf.exports}var oe=Fg(),If={exports:{}},rt={};/**
 * @license React
 * react.production.js
 *
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */var T1;function qg(){if(T1)return rt;T1=1;var o=Symbol.for("react.transitional.element"),l=Symbol.for("react.portal"),r=Symbol.for("react.fragment"),c=Symbol.for("react.strict_mode"),s=Symbol.for("react.profiler"),f=Symbol.for("react.consumer"),h=Symbol.for("react.context"),v=Symbol.for("react.forward_ref"),m=Symbol.for("react.suspense"),d=Symbol.for("react.memo"),x=Symbol.for("react.lazy"),b=Symbol.for("react.activity"),T=Symbol.iterator;function A(C){return C===null||typeof C!="object"?null:(C=T&&C[T]||C["@@iterator"],typeof C=="function"?C:null)}var R={isMounted:function(){return!1},enqueueForceUpdate:function(){},enqueueReplaceState:function(){},enqueueSetState:function(){}},L=Object.assign,S={};function j(C,Q,me){this.props=C,this.context=Q,this.refs=S,this.updater=me||R}j.prototype.isReactComponent={},j.prototype.setState=function(C,Q){if(typeof C!="object"&&typeof C!="function"&&C!=null)throw Error("takes an object of state variables to update or a function which returns an object of state variables.");this.updater.enqueueSetState(this,C,Q,"setState")},j.prototype.forceUpdate=function(C){this.updater.enqueueForceUpdate(this,C,"forceUpdate")};function P(){}P.prototype=j.prototype;function k(C,Q,me){this.props=C,this.context=Q,this.refs=S,this.updater=me||R}var _=k.prototype=new P;_.constructor=k,L(_,j.prototype),_.isPureReactComponent=!0;var $=Array.isArray;function Z(){}var le={H:null,A:null,T:null,S:null},W=Object.prototype.hasOwnProperty;function J(C,Q,me){var F=me.ref;return{$$typeof:o,type:C,key:Q,ref:F!==void 0?F:null,props:me}}function ye(C,Q){return J(C.type,Q,C.props)}function Me(C){return typeof C=="object"&&C!==null&&C.$$typeof===o}function G(C){var Q={"=":"=0",":":"=2"};return"$"+C.replace(/[=:]/g,function(me){return Q[me]})}var N=/\/+/g;function se(C,Q){return typeof C=="object"&&C!==null&&C.key!=null?G(""+C.key):Q.toString(36)}function ne(C){switch(C.status){case"fulfilled":return C.value;case"rejected":throw C.reason;default:switch(typeof C.status=="string"?C.then(Z,Z):(C.status="pending",C.then(function(Q){C.status==="pending"&&(C.status="fulfilled",C.value=Q)},function(Q){C.status==="pending"&&(C.status="rejected",C.reason=Q)})),C.status){case"fulfilled":return C.value;case"rejected":throw C.reason}}throw C}function U(C,Q,me,F,pe){var ve=typeof C;(ve==="undefined"||ve==="boolean")&&(C=null);var Ee=!1;if(C===null)Ee=!0;else switch(ve){case"bigint":case"string":case"number":Ee=!0;break;case"object":switch(C.$$typeof){case o:case l:Ee=!0;break;case x:return Ee=C._init,U(Ee(C._payload),Q,me,F,pe)}}if(Ee)return pe=pe(C),Ee=F===""?"."+se(C,0):F,$(pe)?(me="",Ee!=null&&(me=Ee.replace(N,"$&/")+"/"),U(pe,Q,me,"",function(Ke){return Ke})):pe!=null&&(Me(pe)&&(pe=ye(pe,me+(pe.key==null||C&&C.key===pe.key?"":(""+pe.key).replace(N,"$&/")+"/")+Ee)),Q.push(pe)),1;Ee=0;var ke=F===""?".":F+":";if($(C))for(var ue=0;ue<C.length;ue++)F=C[ue],ve=ke+se(F,ue),Ee+=U(F,Q,me,ve,pe);else if(ue=A(C),typeof ue=="function")for(C=ue.call(C),ue=0;!(F=C.next()).done;)F=F.value,ve=ke+se(F,ue++),Ee+=U(F,Q,me,ve,pe);else if(ve==="object"){if(typeof C.then=="function")return U(ne(C),Q,me,F,pe);throw Q=String(C),Error("Objects are not valid as a React child (found: "+(Q==="[object Object]"?"object with keys {"+Object.keys(C).join(", ")+"}":Q)+"). If you meant to render a collection of children, use an array instead.")}return Ee}function K(C,Q,me){if(C==null)return C;var F=[],pe=0;return U(C,F,"","",function(ve){return Q.call(me,ve,pe++)}),F}function B(C){if(C._status===-1){var Q=C._result;Q=Q(),Q.then(function(me){(C._status===0||C._status===-1)&&(C._status=1,C._result=me)},function(me){(C._status===0||C._status===-1)&&(C._status=2,C._result=me)}),C._status===-1&&(C._status=0,C._result=Q)}if(C._status===1)return C._result.default;throw C._result}var ee=typeof reportError=="function"?reportError:function(C){if(typeof window=="object"&&typeof window.ErrorEvent=="function"){var Q=new window.ErrorEvent("error",{bubbles:!0,cancelable:!0,message:typeof C=="object"&&C!==null&&typeof C.message=="string"?String(C.message):String(C),error:C});if(!window.dispatchEvent(Q))return}else if(typeof process=="object"&&typeof process.emit=="function"){process.emit("uncaughtException",C);return}console.error(C)},be={map:K,forEach:function(C,Q,me){K(C,function(){Q.apply(this,arguments)},me)},count:function(C){var Q=0;return K(C,function(){Q++}),Q},toArray:function(C){return K(C,function(Q){return Q})||[]},only:function(C){if(!Me(C))throw Error("React.Children.only expected to receive a single React element child.");return C}};return rt.Activity=b,rt.Children=be,rt.Component=j,rt.Fragment=r,rt.Profiler=s,rt.PureComponent=k,rt.StrictMode=c,rt.Suspense=m,rt.__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE=le,rt.__COMPILER_RUNTIME={__proto__:null,c:function(C){return le.H.useMemoCache(C)}},rt.cache=function(C){return function(){return C.apply(null,arguments)}},rt.cacheSignal=function(){return null},rt.cloneElement=function(C,Q,me){if(C==null)throw Error("The argument must be a React element, but you passed "+C+".");var F=L({},C.props),pe=C.key;if(Q!=null)for(ve in Q.key!==void 0&&(pe=""+Q.key),Q)!W.call(Q,ve)||ve==="key"||ve==="__self"||ve==="__source"||ve==="ref"&&Q.ref===void 0||(F[ve]=Q[ve]);var ve=arguments.length-2;if(ve===1)F.children=me;else if(1<ve){for(var Ee=Array(ve),ke=0;ke<ve;ke++)Ee[ke]=arguments[ke+2];F.children=Ee}return J(C.type,pe,F)},rt.createContext=function(C){return C={$$typeof:h,_currentValue:C,_currentValue2:C,_threadCount:0,Provider:null,Consumer:null},C.Provider=C,C.Consumer={$$typeof:f,_context:C},C},rt.createElement=function(C,Q,me){var F,pe={},ve=null;if(Q!=null)for(F in Q.key!==void 0&&(ve=""+Q.key),Q)W.call(Q,F)&&F!=="key"&&F!=="__self"&&F!=="__source"&&(pe[F]=Q[F]);var Ee=arguments.length-2;if(Ee===1)pe.children=me;else if(1<Ee){for(var ke=Array(Ee),ue=0;ue<Ee;ue++)ke[ue]=arguments[ue+2];pe.children=ke}if(C&&C.defaultProps)for(F in Ee=C.defaultProps,Ee)pe[F]===void 0&&(pe[F]=Ee[F]);return J(C,ve,pe)},rt.createRef=function(){return{current:null}},rt.forwardRef=function(C){return{$$typeof:v,render:C}},rt.isValidElement=Me,rt.lazy=function(C){return{$$typeof:x,_payload:{_status:-1,_result:C},_init:B}},rt.memo=function(C,Q){return{$$typeof:d,type:C,compare:Q===void 0?null:Q}},rt.startTransition=function(C){var Q=le.T,me={};le.T=me;try{var F=C(),pe=le.S;pe!==null&&pe(me,F),typeof F=="object"&&F!==null&&typeof F.then=="function"&&F.then(Z,ee)}catch(ve){ee(ve)}finally{Q!==null&&me.types!==null&&(Q.types=me.types),le.T=Q}},rt.unstable_useCacheRefresh=function(){return le.H.useCacheRefresh()},rt.use=function(C){return le.H.use(C)},rt.useActionState=function(C,Q,me){return le.H.useActionState(C,Q,me)},rt.useCallback=function(C,Q){return le.H.useCallback(C,Q)},rt.useContext=function(C){return le.H.useContext(C)},rt.useDebugValue=function(){},rt.useDeferredValue=function(C,Q){return le.H.useDeferredValue(C,Q)},rt.useEffect=function(C,Q){return le.H.useEffect(C,Q)},rt.useEffectEvent=function(C){return le.H.useEffectEvent(C)},rt.useId=function(){return le.H.useId()},rt.useImperativeHandle=function(C,Q,me){return le.H.useImperativeHandle(C,Q,me)},rt.useInsertionEffect=function(C,Q){return le.H.useInsertionEffect(C,Q)},rt.useLayoutEffect=function(C,Q){return le.H.useLayoutEffect(C,Q)},rt.useMemo=function(C,Q){return le.H.useMemo(C,Q)},rt.useOptimistic=function(C,Q){return le.H.useOptimistic(C,Q)},rt.useReducer=function(C,Q,me){return le.H.useReducer(C,Q,me)},rt.useRef=function(C){return le.H.useRef(C)},rt.useState=function(C){return le.H.useState(C)},rt.useSyncExternalStore=function(C,Q,me){return le.H.useSyncExternalStore(C,Q,me)},rt.useTransition=function(){return le.H.useTransition()},rt.version="19.2.8",rt}var C1;function Dh(){return C1||(C1=1,If.exports=qg()),If.exports}var dt=Dh(),Jf={exports:{}},qc={},$f={exports:{}},eh={};/**
 * @license React
 * scheduler.production.js
 *
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */var _1;function Gg(){return _1||(_1=1,(function(o){function l(U,K){var B=U.length;U.push(K);e:for(;0<B;){var ee=B-1>>>1,be=U[ee];if(0<s(be,K))U[ee]=K,U[B]=be,B=ee;else break e}}function r(U){return U.length===0?null:U[0]}function c(U){if(U.length===0)return null;var K=U[0],B=U.pop();if(B!==K){U[0]=B;e:for(var ee=0,be=U.length,C=be>>>1;ee<C;){var Q=2*(ee+1)-1,me=U[Q],F=Q+1,pe=U[F];if(0>s(me,B))F<be&&0>s(pe,me)?(U[ee]=pe,U[F]=B,ee=F):(U[ee]=me,U[Q]=B,ee=Q);else if(F<be&&0>s(pe,B))U[ee]=pe,U[F]=B,ee=F;else break e}}return K}function s(U,K){var B=U.sortIndex-K.sortIndex;return B!==0?B:U.id-K.id}if(o.unstable_now=void 0,typeof performance=="object"&&typeof performance.now=="function"){var f=performance;o.unstable_now=function(){return f.now()}}else{var h=Date,v=h.now();o.unstable_now=function(){return h.now()-v}}var m=[],d=[],x=1,b=null,T=3,A=!1,R=!1,L=!1,S=!1,j=typeof setTimeout=="function"?setTimeout:null,P=typeof clearTimeout=="function"?clearTimeout:null,k=typeof setImmediate<"u"?setImmediate:null;function _(U){for(var K=r(d);K!==null;){if(K.callback===null)c(d);else if(K.startTime<=U)c(d),K.sortIndex=K.expirationTime,l(m,K);else break;K=r(d)}}function $(U){if(L=!1,_(U),!R)if(r(m)!==null)R=!0,Z||(Z=!0,G());else{var K=r(d);K!==null&&ne($,K.startTime-U)}}var Z=!1,le=-1,W=5,J=-1;function ye(){return S?!0:!(o.unstable_now()-J<W)}function Me(){if(S=!1,Z){var U=o.unstable_now();J=U;var K=!0;try{e:{R=!1,L&&(L=!1,P(le),le=-1),A=!0;var B=T;try{t:{for(_(U),b=r(m);b!==null&&!(b.expirationTime>U&&ye());){var ee=b.callback;if(typeof ee=="function"){b.callback=null,T=b.priorityLevel;var be=ee(b.expirationTime<=U);if(U=o.unstable_now(),typeof be=="function"){b.callback=be,_(U),K=!0;break t}b===r(m)&&c(m),_(U)}else c(m);b=r(m)}if(b!==null)K=!0;else{var C=r(d);C!==null&&ne($,C.startTime-U),K=!1}}break e}finally{b=null,T=B,A=!1}K=void 0}}finally{K?G():Z=!1}}}var G;if(typeof k=="function")G=function(){k(Me)};else if(typeof MessageChannel<"u"){var N=new MessageChannel,se=N.port2;N.port1.onmessage=Me,G=function(){se.postMessage(null)}}else G=function(){j(Me,0)};function ne(U,K){le=j(function(){U(o.unstable_now())},K)}o.unstable_IdlePriority=5,o.unstable_ImmediatePriority=1,o.unstable_LowPriority=4,o.unstable_NormalPriority=3,o.unstable_Profiling=null,o.unstable_UserBlockingPriority=2,o.unstable_cancelCallback=function(U){U.callback=null},o.unstable_forceFrameRate=function(U){0>U||125<U?console.error("forceFrameRate takes a positive int between 0 and 125, forcing frame rates higher than 125 fps is not supported"):W=0<U?Math.floor(1e3/U):5},o.unstable_getCurrentPriorityLevel=function(){return T},o.unstable_next=function(U){switch(T){case 1:case 2:case 3:var K=3;break;default:K=T}var B=T;T=K;try{return U()}finally{T=B}},o.unstable_requestPaint=function(){S=!0},o.unstable_runWithPriority=function(U,K){switch(U){case 1:case 2:case 3:case 4:case 5:break;default:U=3}var B=T;T=U;try{return K()}finally{T=B}},o.unstable_scheduleCallback=function(U,K,B){var ee=o.unstable_now();switch(typeof B=="object"&&B!==null?(B=B.delay,B=typeof B=="number"&&0<B?ee+B:ee):B=ee,U){case 1:var be=-1;break;case 2:be=250;break;case 5:be=1073741823;break;case 4:be=1e4;break;default:be=5e3}return be=B+be,U={id:x++,callback:K,priorityLevel:U,startTime:B,expirationTime:be,sortIndex:-1},B>ee?(U.sortIndex=B,l(d,U),r(m)===null&&U===r(d)&&(L?(P(le),le=-1):L=!0,ne($,B-ee))):(U.sortIndex=be,l(m,U),R||A||(R=!0,Z||(Z=!0,G()))),U},o.unstable_shouldYield=ye,o.unstable_wrapCallback=function(U){var K=T;return function(){var B=T;T=K;try{return U.apply(this,arguments)}finally{T=B}}}})(eh)),eh}var z1;function Vg(){return z1||(z1=1,$f.exports=Gg()),$f.exports}var th={exports:{}},Ga={};/**
 * @license React
 * react-dom.production.js
 *
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */var A1;function Kg(){if(A1)return Ga;A1=1;var o=Dh();function l(m){var d="https://react.dev/errors/"+m;if(1<arguments.length){d+="?args[]="+encodeURIComponent(arguments[1]);for(var x=2;x<arguments.length;x++)d+="&args[]="+encodeURIComponent(arguments[x])}return"Minified React error #"+m+"; visit "+d+" for the full message or use the non-minified dev environment for full errors and additional helpful warnings."}function r(){}var c={d:{f:r,r:function(){throw Error(l(522))},D:r,C:r,L:r,m:r,X:r,S:r,M:r},p:0,findDOMNode:null},s=Symbol.for("react.portal");function f(m,d,x){var b=3<arguments.length&&arguments[3]!==void 0?arguments[3]:null;return{$$typeof:s,key:b==null?null:""+b,children:m,containerInfo:d,implementation:x}}var h=o.__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE;function v(m,d){if(m==="font")return"";if(typeof d=="string")return d==="use-credentials"?d:""}return Ga.__DOM_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE=c,Ga.createPortal=function(m,d){var x=2<arguments.length&&arguments[2]!==void 0?arguments[2]:null;if(!d||d.nodeType!==1&&d.nodeType!==9&&d.nodeType!==11)throw Error(l(299));return f(m,d,null,x)},Ga.flushSync=function(m){var d=h.T,x=c.p;try{if(h.T=null,c.p=2,m)return m()}finally{h.T=d,c.p=x,c.d.f()}},Ga.preconnect=function(m,d){typeof m=="string"&&(d?(d=d.crossOrigin,d=typeof d=="string"?d==="use-credentials"?d:"":void 0):d=null,c.d.C(m,d))},Ga.prefetchDNS=function(m){typeof m=="string"&&c.d.D(m)},Ga.preinit=function(m,d){if(typeof m=="string"&&d&&typeof d.as=="string"){var x=d.as,b=v(x,d.crossOrigin),T=typeof d.integrity=="string"?d.integrity:void 0,A=typeof d.fetchPriority=="string"?d.fetchPriority:void 0;x==="style"?c.d.S(m,typeof d.precedence=="string"?d.precedence:void 0,{crossOrigin:b,integrity:T,fetchPriority:A}):x==="script"&&c.d.X(m,{crossOrigin:b,integrity:T,fetchPriority:A,nonce:typeof d.nonce=="string"?d.nonce:void 0})}},Ga.preinitModule=function(m,d){if(typeof m=="string")if(typeof d=="object"&&d!==null){if(d.as==null||d.as==="script"){var x=v(d.as,d.crossOrigin);c.d.M(m,{crossOrigin:x,integrity:typeof d.integrity=="string"?d.integrity:void 0,nonce:typeof d.nonce=="string"?d.nonce:void 0})}}else d==null&&c.d.M(m)},Ga.preload=function(m,d){if(typeof m=="string"&&typeof d=="object"&&d!==null&&typeof d.as=="string"){var x=d.as,b=v(x,d.crossOrigin);c.d.L(m,x,{crossOrigin:b,integrity:typeof d.integrity=="string"?d.integrity:void 0,nonce:typeof d.nonce=="string"?d.nonce:void 0,type:typeof d.type=="string"?d.type:void 0,fetchPriority:typeof d.fetchPriority=="string"?d.fetchPriority:void 0,referrerPolicy:typeof d.referrerPolicy=="string"?d.referrerPolicy:void 0,imageSrcSet:typeof d.imageSrcSet=="string"?d.imageSrcSet:void 0,imageSizes:typeof d.imageSizes=="string"?d.imageSizes:void 0,media:typeof d.media=="string"?d.media:void 0})}},Ga.preloadModule=function(m,d){if(typeof m=="string")if(d){var x=v(d.as,d.crossOrigin);c.d.m(m,{as:typeof d.as=="string"&&d.as!=="script"?d.as:void 0,crossOrigin:x,integrity:typeof d.integrity=="string"?d.integrity:void 0})}else c.d.m(m)},Ga.requestFormReset=function(m){c.d.r(m)},Ga.unstable_batchedUpdates=function(m,d){return m(d)},Ga.useFormState=function(m,d,x){return h.H.useFormState(m,d,x)},Ga.useFormStatus=function(){return h.H.useHostTransitionStatus()},Ga.version="19.2.8",Ga}var E1;function Pg(){if(E1)return th.exports;E1=1;function o(){if(!(typeof __REACT_DEVTOOLS_GLOBAL_HOOK__>"u"||typeof __REACT_DEVTOOLS_GLOBAL_HOOK__.checkDCE!="function"))try{__REACT_DEVTOOLS_GLOBAL_HOOK__.checkDCE(o)}catch(l){console.error(l)}}return o(),th.exports=Kg(),th.exports}/**
 * @license React
 * react-dom-client.production.js
 *
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */var R1;function Yg(){if(R1)return qc;R1=1;var o=Vg(),l=Dh(),r=Pg();function c(e){var t="https://react.dev/errors/"+e;if(1<arguments.length){t+="?args[]="+encodeURIComponent(arguments[1]);for(var a=2;a<arguments.length;a++)t+="&args[]="+encodeURIComponent(arguments[a])}return"Minified React error #"+e+"; visit "+t+" for the full message or use the non-minified dev environment for full errors and additional helpful warnings."}function s(e){return!(!e||e.nodeType!==1&&e.nodeType!==9&&e.nodeType!==11)}function f(e){var t=e,a=e;if(e.alternate)for(;t.return;)t=t.return;else{e=t;do t=e,(t.flags&4098)!==0&&(a=t.return),e=t.return;while(e)}return t.tag===3?a:null}function h(e){if(e.tag===13){var t=e.memoizedState;if(t===null&&(e=e.alternate,e!==null&&(t=e.memoizedState)),t!==null)return t.dehydrated}return null}function v(e){if(e.tag===31){var t=e.memoizedState;if(t===null&&(e=e.alternate,e!==null&&(t=e.memoizedState)),t!==null)return t.dehydrated}return null}function m(e){if(f(e)!==e)throw Error(c(188))}function d(e){var t=e.alternate;if(!t){if(t=f(e),t===null)throw Error(c(188));return t!==e?null:e}for(var a=e,n=t;;){var i=a.return;if(i===null)break;var u=i.alternate;if(u===null){if(n=i.return,n!==null){a=n;continue}break}if(i.child===u.child){for(u=i.child;u;){if(u===a)return m(i),e;if(u===n)return m(i),t;u=u.sibling}throw Error(c(188))}if(a.return!==n.return)a=i,n=u;else{for(var p=!1,w=i.child;w;){if(w===a){p=!0,a=i,n=u;break}if(w===n){p=!0,n=i,a=u;break}w=w.sibling}if(!p){for(w=u.child;w;){if(w===a){p=!0,a=u,n=i;break}if(w===n){p=!0,n=u,a=i;break}w=w.sibling}if(!p)throw Error(c(189))}}if(a.alternate!==n)throw Error(c(190))}if(a.tag!==3)throw Error(c(188));return a.stateNode.current===a?e:t}function x(e){var t=e.tag;if(t===5||t===26||t===27||t===6)return e;for(e=e.child;e!==null;){if(t=x(e),t!==null)return t;e=e.sibling}return null}var b=Object.assign,T=Symbol.for("react.element"),A=Symbol.for("react.transitional.element"),R=Symbol.for("react.portal"),L=Symbol.for("react.fragment"),S=Symbol.for("react.strict_mode"),j=Symbol.for("react.profiler"),P=Symbol.for("react.consumer"),k=Symbol.for("react.context"),_=Symbol.for("react.forward_ref"),$=Symbol.for("react.suspense"),Z=Symbol.for("react.suspense_list"),le=Symbol.for("react.memo"),W=Symbol.for("react.lazy"),J=Symbol.for("react.activity"),ye=Symbol.for("react.memo_cache_sentinel"),Me=Symbol.iterator;function G(e){return e===null||typeof e!="object"?null:(e=Me&&e[Me]||e["@@iterator"],typeof e=="function"?e:null)}var N=Symbol.for("react.client.reference");function se(e){if(e==null)return null;if(typeof e=="function")return e.$$typeof===N?null:e.displayName||e.name||null;if(typeof e=="string")return e;switch(e){case L:return"Fragment";case j:return"Profiler";case S:return"StrictMode";case $:return"Suspense";case Z:return"SuspenseList";case J:return"Activity"}if(typeof e=="object")switch(e.$$typeof){case R:return"Portal";case k:return e.displayName||"Context";case P:return(e._context.displayName||"Context")+".Consumer";case _:var t=e.render;return e=e.displayName,e||(e=t.displayName||t.name||"",e=e!==""?"ForwardRef("+e+")":"ForwardRef"),e;case le:return t=e.displayName||null,t!==null?t:se(e.type)||"Memo";case W:t=e._payload,e=e._init;try{return se(e(t))}catch{}}return null}var ne=Array.isArray,U=l.__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE,K=r.__DOM_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE,B={pending:!1,data:null,method:null,action:null},ee=[],be=-1;function C(e){return{current:e}}function Q(e){0>be||(e.current=ee[be],ee[be]=null,be--)}function me(e,t){be++,ee[be]=e.current,e.current=t}var F=C(null),pe=C(null),ve=C(null),Ee=C(null);function ke(e,t){switch(me(ve,t),me(pe,e),me(F,null),t.nodeType){case 9:case 11:e=(e=t.documentElement)&&(e=e.namespaceURI)?Hm(e):0;break;default:if(e=t.tagName,t=t.namespaceURI)t=Hm(t),e=Lm(t,e);else switch(e){case"svg":e=1;break;case"math":e=2;break;default:e=0}}Q(F),me(F,e)}function ue(){Q(F),Q(pe),Q(ve)}function Ke(e){e.memoizedState!==null&&me(Ee,e);var t=F.current,a=Lm(t,e.type);t!==a&&(me(pe,e),me(F,a))}function I(e){pe.current===e&&(Q(F),Q(pe)),Ee.current===e&&(Q(Ee),Oc._currentValue=B)}var De,E;function Pe(e){if(De===void 0)try{throw Error()}catch(a){var t=a.stack.trim().match(/\n( *(at )?)/);De=t&&t[1]||"",E=-1<a.stack.indexOf(`
    at`)?" (<anonymous>)":-1<a.stack.indexOf("@")?"@unknown:0:0":""}return`
`+De+e+E}var Je=!1;function tt(e,t){if(!e||Je)return"";Je=!0;var a=Error.prepareStackTrace;Error.prepareStackTrace=void 0;try{var n={DetermineComponentFrameRoot:function(){try{if(t){var Re=function(){throw Error()};if(Object.defineProperty(Re.prototype,"props",{set:function(){throw Error()}}),typeof Reflect=="object"&&Reflect.construct){try{Reflect.construct(Re,[])}catch(ge){var de=ge}Reflect.construct(e,[],Re)}else{try{Re.call()}catch(ge){de=ge}e.call(Re.prototype)}}else{try{throw Error()}catch(ge){de=ge}(Re=e())&&typeof Re.catch=="function"&&Re.catch(function(){})}}catch(ge){if(ge&&de&&typeof ge.stack=="string")return[ge.stack,de.stack]}return[null,null]}};n.DetermineComponentFrameRoot.displayName="DetermineComponentFrameRoot";var i=Object.getOwnPropertyDescriptor(n.DetermineComponentFrameRoot,"name");i&&i.configurable&&Object.defineProperty(n.DetermineComponentFrameRoot,"name",{value:"DetermineComponentFrameRoot"});var u=n.DetermineComponentFrameRoot(),p=u[0],w=u[1];if(p&&w){var V=p.split(`
`),ce=w.split(`
`);for(i=n=0;n<V.length&&!V[n].includes("DetermineComponentFrameRoot");)n++;for(;i<ce.length&&!ce[i].includes("DetermineComponentFrameRoot");)i++;if(n===V.length||i===ce.length)for(n=V.length-1,i=ce.length-1;1<=n&&0<=i&&V[n]!==ce[i];)i--;for(;1<=n&&0<=i;n--,i--)if(V[n]!==ce[i]){if(n!==1||i!==1)do if(n--,i--,0>i||V[n]!==ce[i]){var Te=`
`+V[n].replace(" at new "," at ");return e.displayName&&Te.includes("<anonymous>")&&(Te=Te.replace("<anonymous>",e.displayName)),Te}while(1<=n&&0<=i);break}}}finally{Je=!1,Error.prepareStackTrace=a}return(a=e?e.displayName||e.name:"")?Pe(a):""}function Ct(e,t){switch(e.tag){case 26:case 27:case 5:return Pe(e.type);case 16:return Pe("Lazy");case 13:return e.child!==t&&t!==null?Pe("Suspense Fallback"):Pe("Suspense");case 19:return Pe("SuspenseList");case 0:case 15:return tt(e.type,!1);case 11:return tt(e.type.render,!1);case 1:return tt(e.type,!0);case 31:return Pe("Activity");default:return""}}function Ft(e){try{var t="",a=null;do t+=Ct(e,a),a=e,e=e.return;while(e);return t}catch(n){return`
Error generating stack: `+n.message+`
`+n.stack}}var It=Object.prototype.hasOwnProperty,ia=o.unstable_scheduleCallback,na=o.unstable_cancelCallback,hn=o.unstable_shouldYield,Na=o.unstable_requestPaint,Et=o.unstable_now,wo=o.unstable_getCurrentPriorityLevel,ra=o.unstable_ImmediatePriority,Da=o.unstable_UserBlockingPriority,Wa=o.unstable_NormalPriority,dn=o.unstable_LowPriority,ka=o.unstable_IdlePriority,mn=o.log,Ja=o.unstable_setDisableYieldValue,pn=null,oa=null;function vn(e){if(typeof mn=="function"&&Ja(e),oa&&typeof oa.setStrictMode=="function")try{oa.setStrictMode(pn,e)}catch{}}var da=Math.clz32?Math.clz32:ft,bo=Math.log,Mo=Math.LN2;function ft(e){return e>>>=0,e===0?32:31-(bo(e)/Mo|0)|0}var Ua=256,Xa=262144,rl=4194304;function So(e){var t=e&42;if(t!==0)return t;switch(e&-e){case 1:return 1;case 2:return 2;case 4:return 4;case 8:return 8;case 16:return 16;case 32:return 32;case 64:return 64;case 128:return 128;case 256:case 512:case 1024:case 2048:case 4096:case 8192:case 16384:case 32768:case 65536:case 131072:return e&261888;case 262144:case 524288:case 1048576:case 2097152:return e&3932160;case 4194304:case 8388608:case 16777216:case 33554432:return e&62914560;case 67108864:return 67108864;case 134217728:return 134217728;case 268435456:return 268435456;case 536870912:return 536870912;case 1073741824:return 0;default:return e}}function Gs(e,t,a){var n=e.pendingLanes;if(n===0)return 0;var i=0,u=e.suspendedLanes,p=e.pingedLanes;e=e.warmLanes;var w=n&134217727;return w!==0?(n=w&~u,n!==0?i=So(n):(p&=w,p!==0?i=So(p):a||(a=w&~e,a!==0&&(i=So(a))))):(w=n&~u,w!==0?i=So(w):p!==0?i=So(p):a||(a=n&~e,a!==0&&(i=So(a)))),i===0?0:t!==0&&t!==i&&(t&u)===0&&(u=i&-i,a=t&-t,u>=a||u===32&&(a&4194048)!==0)?t:i}function cl(e,t){return(e.pendingLanes&~(e.suspendedLanes&~e.pingedLanes)&t)===0}function En(e,t){switch(e){case 1:case 2:case 4:case 8:case 64:return t+250;case 16:case 32:case 128:case 256:case 512:case 1024:case 2048:case 4096:case 8192:case 16384:case 32768:case 65536:case 131072:case 262144:case 524288:case 1048576:case 2097152:return t+5e3;case 4194304:case 8388608:case 16777216:case 33554432:return-1;case 67108864:case 134217728:case 268435456:case 536870912:case 1073741824:return-1;default:return-1}}function Zc(){var e=rl;return rl<<=1,(rl&62914560)===0&&(rl=4194304),e}function jr(e){for(var t=[],a=0;31>a;a++)t.push(e);return t}function Vs(e,t){e.pendingLanes|=t,t!==268435456&&(e.suspendedLanes=0,e.pingedLanes=0,e.warmLanes=0)}function Qc(e,t,a,n,i,u){var p=e.pendingLanes;e.pendingLanes=a,e.suspendedLanes=0,e.pingedLanes=0,e.warmLanes=0,e.expiredLanes&=a,e.entangledLanes&=a,e.errorRecoveryDisabledLanes&=a,e.shellSuspendCounter=0;var w=e.entanglements,V=e.expirationTimes,ce=e.hiddenUpdates;for(a=p&~a;0<a;){var Te=31-da(a),Re=1<<Te;w[Te]=0,V[Te]=-1;var de=ce[Te];if(de!==null)for(ce[Te]=null,Te=0;Te<de.length;Te++){var ge=de[Te];ge!==null&&(ge.lane&=-536870913)}a&=~Re}n!==0&&Fr(e,n,0),u!==0&&i===0&&e.tag!==0&&(e.suspendedLanes|=u&~(p&~t))}function Fr(e,t,a){e.pendingLanes|=t,e.suspendedLanes&=~t;var n=31-da(t);e.entangledLanes|=t,e.entanglements[n]=e.entanglements[n]|1073741824|a&261930}function Li(e,t){var a=e.entangledLanes|=t;for(e=e.entanglements;a;){var n=31-da(a),i=1<<n;i&t|e[n]&t&&(e[n]|=t),a&=~i}}function Rn(e,t){var a=t&-t;return a=(a&42)!==0?1:Ks(a),(a&(e.suspendedLanes|t))!==0?0:a}function Ks(e){switch(e){case 2:e=1;break;case 8:e=4;break;case 32:e=16;break;case 256:case 512:case 1024:case 2048:case 4096:case 8192:case 16384:case 32768:case 65536:case 131072:case 262144:case 524288:case 1048576:case 2097152:case 4194304:case 8388608:case 16777216:case 33554432:e=128;break;case 268435456:e=134217728;break;default:e=0}return e}function os(e){return e&=-e,2<e?8<e?(e&134217727)!==0?32:268435456:8:2}function qr(){var e=K.p;return e!==0?e:(e=window.event,e===void 0?32:i1(e.type))}function Gr(e,t){var a=K.p;try{return K.p=e,t()}finally{K.p=a}}var Nn=Math.random().toString(36).slice(2),la="__reactFiber$"+Nn,ga="__reactProps$"+Nn,$n="__reactContainer$"+Nn,Ps="__reactEvents$"+Nn,Ic="__reactListeners$"+Nn,ji="__reactHandles$"+Nn,Fi="__reactResources$"+Nn,ul="__reactMarker$"+Nn;function Ys(e){delete e[la],delete e[ga],delete e[Ps],delete e[Ic],delete e[ji]}function To(e){var t=e[la];if(t)return t;for(var a=e.parentNode;a;){if(t=a[$n]||a[la]){if(a=t.alternate,t.child!==null||a!==null&&a.child!==null)for(e=Pm(e);e!==null;){if(a=e[la])return a;e=Pm(e)}return t}e=a,a=e.parentNode}return null}function Co(e){if(e=e[la]||e[$n]){var t=e.tag;if(t===5||t===6||t===13||t===31||t===26||t===27||t===3)return e}return null}function fl(e){var t=e.tag;if(t===5||t===26||t===27||t===6)return e.stateNode;throw Error(c(33))}function _o(e){var t=e[Fi];return t||(t=e[Fi]={hoistableStyles:new Map,hoistableScripts:new Map}),t}function ta(e){e[ul]=!0}var qi=new Set,Gi={};function eo(e,t){zo(e,t),zo(e+"Capture",t)}function zo(e,t){for(Gi[e]=t,e=0;e<t.length;e++)qi.add(t[e])}var Vr=RegExp("^[:A-Z_a-z\\u00C0-\\u00D6\\u00D8-\\u00F6\\u00F8-\\u02FF\\u0370-\\u037D\\u037F-\\u1FFF\\u200C-\\u200D\\u2070-\\u218F\\u2C00-\\u2FEF\\u3001-\\uD7FF\\uF900-\\uFDCF\\uFDF0-\\uFFFD][:A-Z_a-z\\u00C0-\\u00D6\\u00D8-\\u00F6\\u00F8-\\u02FF\\u0370-\\u037D\\u037F-\\u1FFF\\u200C-\\u200D\\u2070-\\u218F\\u2C00-\\u2FEF\\u3001-\\uD7FF\\uF900-\\uFDCF\\uFDF0-\\uFFFD\\-.0-9\\u00B7\\u0300-\\u036F\\u203F-\\u2040]*$"),Ws={},Vi={};function Kr(e){return It.call(Vi,e)?!0:It.call(Ws,e)?!1:Vr.test(e)?Vi[e]=!0:(Ws[e]=!0,!1)}function ls(e,t,a){if(Kr(t))if(a===null)e.removeAttribute(t);else{switch(typeof a){case"undefined":case"function":case"symbol":e.removeAttribute(t);return;case"boolean":var n=t.toLowerCase().slice(0,5);if(n!=="data-"&&n!=="aria-"){e.removeAttribute(t);return}}e.setAttribute(t,""+a)}}function ss(e,t,a){if(a===null)e.removeAttribute(t);else{switch(typeof a){case"undefined":case"function":case"symbol":case"boolean":e.removeAttribute(t);return}e.setAttribute(t,""+a)}}function Dn(e,t,a,n){if(n===null)e.removeAttribute(a);else{switch(typeof n){case"undefined":case"function":case"symbol":case"boolean":e.removeAttribute(a);return}e.setAttributeNS(t,a,""+n)}}function Yt(e){switch(typeof e){case"bigint":case"boolean":case"number":case"string":case"undefined":return e;case"object":return e;default:return""}}function is(e){var t=e.type;return(e=e.nodeName)&&e.toLowerCase()==="input"&&(t==="checkbox"||t==="radio")}function rs(e,t,a){var n=Object.getOwnPropertyDescriptor(e.constructor.prototype,t);if(!e.hasOwnProperty(t)&&typeof n<"u"&&typeof n.get=="function"&&typeof n.set=="function"){var i=n.get,u=n.set;return Object.defineProperty(e,t,{configurable:!0,get:function(){return i.call(this)},set:function(p){a=""+p,u.call(this,p)}}),Object.defineProperty(e,t,{enumerable:n.enumerable}),{getValue:function(){return a},setValue:function(p){a=""+p},stopTracking:function(){e._valueTracker=null,delete e[t]}}}}function Ao(e){if(!e._valueTracker){var t=is(e)?"checked":"value";e._valueTracker=rs(e,t,""+e[t])}}function Jc(e){if(!e)return!1;var t=e._valueTracker;if(!t)return!0;var a=t.getValue(),n="";return e&&(n=is(e)?e.checked?"true":"false":e.value),e=n,e!==a?(t.setValue(e),!0):!1}function Ki(e){if(e=e||(typeof document<"u"?document:void 0),typeof e>"u")return null;try{return e.activeElement||e.body}catch{return e.body}}var Mt=/[\n"\\]/g;function nt(e){return e.replace(Mt,function(t){return"\\"+t.charCodeAt(0).toString(16)+" "})}function $a(e,t,a,n,i,u,p,w){e.name="",p!=null&&typeof p!="function"&&typeof p!="symbol"&&typeof p!="boolean"?e.type=p:e.removeAttribute("type"),t!=null?p==="number"?(t===0&&e.value===""||e.value!=t)&&(e.value=""+Yt(t)):e.value!==""+Yt(t)&&(e.value=""+Yt(t)):p!=="submit"&&p!=="reset"||e.removeAttribute("value"),t!=null?Eo(e,p,Yt(t)):a!=null?Eo(e,p,Yt(a)):n!=null&&e.removeAttribute("value"),i==null&&u!=null&&(e.defaultChecked=!!u),i!=null&&(e.checked=i&&typeof i!="function"&&typeof i!="symbol"),w!=null&&typeof w!="function"&&typeof w!="symbol"&&typeof w!="boolean"?e.name=""+Yt(w):e.removeAttribute("name")}function cs(e,t,a,n,i,u,p,w){if(u!=null&&typeof u!="function"&&typeof u!="symbol"&&typeof u!="boolean"&&(e.type=u),t!=null||a!=null){if(!(u!=="submit"&&u!=="reset"||t!=null)){Ao(e);return}a=a!=null?""+Yt(a):"",t=t!=null?""+Yt(t):a,w||t===e.value||(e.value=t),e.defaultValue=t}n=n??i,n=typeof n!="function"&&typeof n!="symbol"&&!!n,e.checked=w?e.checked:!!n,e.defaultChecked=!!n,p!=null&&typeof p!="function"&&typeof p!="symbol"&&typeof p!="boolean"&&(e.name=p),Ao(e)}function Eo(e,t,a){t==="number"&&Ki(e.ownerDocument)===e||e.defaultValue===""+a||(e.defaultValue=""+a)}function Ro(e,t,a,n){if(e=e.options,t){t={};for(var i=0;i<a.length;i++)t["$"+a[i]]=!0;for(a=0;a<e.length;a++)i=t.hasOwnProperty("$"+e[a].value),e[a].selected!==i&&(e[a].selected=i),i&&n&&(e[a].defaultSelected=!0)}else{for(a=""+Yt(a),t=null,i=0;i<e.length;i++){if(e[i].value===a){e[i].selected=!0,n&&(e[i].defaultSelected=!0);return}t!==null||e[i].disabled||(t=e[i])}t!==null&&(t.selected=!0)}}function Pr(e,t,a){if(t!=null&&(t=""+Yt(t),t!==e.value&&(e.value=t),a==null)){e.defaultValue!==t&&(e.defaultValue=t);return}e.defaultValue=a!=null?""+Yt(a):""}function hl(e,t,a,n){if(t==null){if(n!=null){if(a!=null)throw Error(c(92));if(ne(n)){if(1<n.length)throw Error(c(93));n=n[0]}a=n}a==null&&(a=""),t=a}a=Yt(t),e.defaultValue=a,n=e.textContent,n===a&&n!==""&&n!==null&&(e.value=n),Ao(e)}function dl(e,t){if(t){var a=e.firstChild;if(a&&a===e.lastChild&&a.nodeType===3){a.nodeValue=t;return}}e.textContent=t}var $c=new Set("animationIterationCount aspectRatio borderImageOutset borderImageSlice borderImageWidth boxFlex boxFlexGroup boxOrdinalGroup columnCount columns flex flexGrow flexPositive flexShrink flexNegative flexOrder gridArea gridRow gridRowEnd gridRowSpan gridRowStart gridColumn gridColumnEnd gridColumnSpan gridColumnStart fontWeight lineClamp lineHeight opacity order orphans scale tabSize widows zIndex zoom fillOpacity floodOpacity stopOpacity strokeDasharray strokeDashoffset strokeMiterlimit strokeOpacity strokeWidth MozAnimationIterationCount MozBoxFlex MozBoxFlexGroup MozLineClamp msAnimationIterationCount msFlex msZoom msFlexGrow msFlexNegative msFlexOrder msFlexPositive msFlexShrink msGridColumn msGridColumnSpan msGridRow msGridRowSpan WebkitAnimationIterationCount WebkitBoxFlex WebKitBoxFlexGroup WebkitBoxOrdinalGroup WebkitColumnCount WebkitColumns WebkitFlex WebkitFlexGrow WebkitFlexPositive WebkitFlexShrink WebkitLineClamp".split(" "));function ml(e,t,a){var n=t.indexOf("--")===0;a==null||typeof a=="boolean"||a===""?n?e.setProperty(t,""):t==="float"?e.cssFloat="":e[t]="":n?e.setProperty(t,a):typeof a!="number"||a===0||$c.has(t)?t==="float"?e.cssFloat=a:e[t]=(""+a).trim():e[t]=a+"px"}function Xs(e,t,a){if(t!=null&&typeof t!="object")throw Error(c(62));if(e=e.style,a!=null){for(var n in a)!a.hasOwnProperty(n)||t!=null&&t.hasOwnProperty(n)||(n.indexOf("--")===0?e.setProperty(n,""):n==="float"?e.cssFloat="":e[n]="");for(var i in t)n=t[i],t.hasOwnProperty(i)&&a[i]!==n&&ml(e,i,n)}else for(var u in t)t.hasOwnProperty(u)&&ml(e,u,t[u])}function Pi(e){if(e.indexOf("-")===-1)return!1;switch(e){case"annotation-xml":case"color-profile":case"font-face":case"font-face-src":case"font-face-uri":case"font-face-format":case"font-face-name":case"missing-glyph":return!1;default:return!0}}var Tu=new Map([["acceptCharset","accept-charset"],["htmlFor","for"],["httpEquiv","http-equiv"],["crossOrigin","crossorigin"],["accentHeight","accent-height"],["alignmentBaseline","alignment-baseline"],["arabicForm","arabic-form"],["baselineShift","baseline-shift"],["capHeight","cap-height"],["clipPath","clip-path"],["clipRule","clip-rule"],["colorInterpolation","color-interpolation"],["colorInterpolationFilters","color-interpolation-filters"],["colorProfile","color-profile"],["colorRendering","color-rendering"],["dominantBaseline","dominant-baseline"],["enableBackground","enable-background"],["fillOpacity","fill-opacity"],["fillRule","fill-rule"],["floodColor","flood-color"],["floodOpacity","flood-opacity"],["fontFamily","font-family"],["fontSize","font-size"],["fontSizeAdjust","font-size-adjust"],["fontStretch","font-stretch"],["fontStyle","font-style"],["fontVariant","font-variant"],["fontWeight","font-weight"],["glyphName","glyph-name"],["glyphOrientationHorizontal","glyph-orientation-horizontal"],["glyphOrientationVertical","glyph-orientation-vertical"],["horizAdvX","horiz-adv-x"],["horizOriginX","horiz-origin-x"],["imageRendering","image-rendering"],["letterSpacing","letter-spacing"],["lightingColor","lighting-color"],["markerEnd","marker-end"],["markerMid","marker-mid"],["markerStart","marker-start"],["overlinePosition","overline-position"],["overlineThickness","overline-thickness"],["paintOrder","paint-order"],["panose-1","panose-1"],["pointerEvents","pointer-events"],["renderingIntent","rendering-intent"],["shapeRendering","shape-rendering"],["stopColor","stop-color"],["stopOpacity","stop-opacity"],["strikethroughPosition","strikethrough-position"],["strikethroughThickness","strikethrough-thickness"],["strokeDasharray","stroke-dasharray"],["strokeDashoffset","stroke-dashoffset"],["strokeLinecap","stroke-linecap"],["strokeLinejoin","stroke-linejoin"],["strokeMiterlimit","stroke-miterlimit"],["strokeOpacity","stroke-opacity"],["strokeWidth","stroke-width"],["textAnchor","text-anchor"],["textDecoration","text-decoration"],["textRendering","text-rendering"],["transformOrigin","transform-origin"],["underlinePosition","underline-position"],["underlineThickness","underline-thickness"],["unicodeBidi","unicode-bidi"],["unicodeRange","unicode-range"],["unitsPerEm","units-per-em"],["vAlphabetic","v-alphabetic"],["vHanging","v-hanging"],["vIdeographic","v-ideographic"],["vMathematical","v-mathematical"],["vectorEffect","vector-effect"],["vertAdvY","vert-adv-y"],["vertOriginX","vert-origin-x"],["vertOriginY","vert-origin-y"],["wordSpacing","word-spacing"],["writingMode","writing-mode"],["xmlnsXlink","xmlns:xlink"],["xHeight","x-height"]]),Yi=/^[\u0000-\u001F ]*j[\r\n\t]*a[\r\n\t]*v[\r\n\t]*a[\r\n\t]*s[\r\n\t]*c[\r\n\t]*r[\r\n\t]*i[\r\n\t]*p[\r\n\t]*t[\r\n\t]*:/i;function pl(e){return Yi.test(""+e)?"javascript:throw new Error('React has blocked a javascript: URL as a security precaution.')":e}function to(){}var lt=null;function st(e){return e=e.target||e.srcElement||window,e.correspondingUseElement&&(e=e.correspondingUseElement),e.nodeType===3?e.parentNode:e}var us=null,kn=null;function fs(e){var t=Co(e);if(t&&(e=t.stateNode)){var a=e[ga]||null;e:switch(e=t.stateNode,t.type){case"input":if($a(e,a.value,a.defaultValue,a.defaultValue,a.checked,a.defaultChecked,a.type,a.name),t=a.name,a.type==="radio"&&t!=null){for(a=e;a.parentNode;)a=a.parentNode;for(a=a.querySelectorAll('input[name="'+nt(""+t)+'"][type="radio"]'),t=0;t<a.length;t++){var n=a[t];if(n!==e&&n.form===e.form){var i=n[ga]||null;if(!i)throw Error(c(90));$a(n,i.value,i.defaultValue,i.defaultValue,i.checked,i.defaultChecked,i.type,i.name)}}for(t=0;t<a.length;t++)n=a[t],n.form===e.form&&Jc(n)}break e;case"textarea":Pr(e,a.value,a.defaultValue);break e;case"select":t=a.value,t!=null&&Ro(e,!!a.multiple,t,!1)}}}var Zs=!1;function Yr(e,t,a){if(Zs)return e(t,a);Zs=!0;try{var n=e(t);return n}finally{if(Zs=!1,(us!==null||kn!==null)&&(A0(),us&&(t=us,e=kn,kn=us=null,fs(t),e)))for(t=0;t<e.length;t++)fs(e[t])}}function vl(e,t){var a=e.stateNode;if(a===null)return null;var n=a[ga]||null;if(n===null)return null;a=n[t];e:switch(t){case"onClick":case"onClickCapture":case"onDoubleClick":case"onDoubleClickCapture":case"onMouseDown":case"onMouseDownCapture":case"onMouseMove":case"onMouseMoveCapture":case"onMouseUp":case"onMouseUpCapture":case"onMouseEnter":(n=!n.disabled)||(e=e.type,n=!(e==="button"||e==="input"||e==="select"||e==="textarea")),e=!n;break e;default:e=!1}if(e)return null;if(a&&typeof a!="function")throw Error(c(231,t,typeof a));return a}var ao=!(typeof window>"u"||typeof window.document>"u"||typeof window.document.createElement>"u"),Qs=!1;if(ao)try{var Un={};Object.defineProperty(Un,"passive",{get:function(){Qs=!0}}),window.addEventListener("test",Un,Un),window.removeEventListener("test",Un,Un)}catch{Qs=!1}var gn=null,Wi=null,Is=null;function hs(){if(Is)return Is;var e,t=Wi,a=t.length,n,i="value"in gn?gn.value:gn.textContent,u=i.length;for(e=0;e<a&&t[e]===i[e];e++);var p=a-e;for(n=1;n<=p&&t[a-n]===i[u-n];n++);return Is=i.slice(e,1<n?1-n:void 0)}function gl(e){var t=e.keyCode;return"charCode"in e?(e=e.charCode,e===0&&t===13&&(e=13)):e=t,e===10&&(e=13),32<=e||e===13?e:0}function Xi(){return!0}function Dt(){return!1}function Jt(e){function t(a,n,i,u,p){this._reactName=a,this._targetInst=i,this.type=n,this.nativeEvent=u,this.target=p,this.currentTarget=null;for(var w in e)e.hasOwnProperty(w)&&(a=e[w],this[w]=a?a(u):u[w]);return this.isDefaultPrevented=(u.defaultPrevented!=null?u.defaultPrevented:u.returnValue===!1)?Xi:Dt,this.isPropagationStopped=Dt,this}return b(t.prototype,{preventDefault:function(){this.defaultPrevented=!0;var a=this.nativeEvent;a&&(a.preventDefault?a.preventDefault():typeof a.returnValue!="unknown"&&(a.returnValue=!1),this.isDefaultPrevented=Xi)},stopPropagation:function(){var a=this.nativeEvent;a&&(a.stopPropagation?a.stopPropagation():typeof a.cancelBubble!="unknown"&&(a.cancelBubble=!0),this.isPropagationStopped=Xi)},persist:function(){},isPersistent:Xi}),t}var yl={eventPhase:0,bubbles:0,cancelable:0,timeStamp:function(e){return e.timeStamp||Date.now()},defaultPrevented:0,isTrusted:0},Js=Jt(yl),No=b({},yl,{view:0,detail:0}),Cu=Jt(No),Wr,Xr,Do,Zi=b({},No,{screenX:0,screenY:0,clientX:0,clientY:0,pageX:0,pageY:0,ctrlKey:0,shiftKey:0,altKey:0,metaKey:0,getModifierState:Ir,button:0,buttons:0,relatedTarget:function(e){return e.relatedTarget===void 0?e.fromElement===e.srcElement?e.toElement:e.fromElement:e.relatedTarget},movementX:function(e){return"movementX"in e?e.movementX:(e!==Do&&(Do&&e.type==="mousemove"?(Wr=e.screenX-Do.screenX,Xr=e.screenY-Do.screenY):Xr=Wr=0,Do=e),Wr)},movementY:function(e){return"movementY"in e?e.movementY:Xr}}),Zr=Jt(Zi),_u=b({},Zi,{dataTransfer:0}),On=Jt(_u),ko=b({},No,{relatedTarget:0}),xl=Jt(ko),wl=b({},yl,{animationName:0,elapsedTime:0,pseudoElement:0}),Qr=Jt(wl),e0=b({},yl,{clipboardData:function(e){return"clipboardData"in e?e.clipboardData:window.clipboardData}}),t0=Jt(e0),zu=b({},yl,{data:0}),a0=Jt(zu),Au={Esc:"Escape",Spacebar:" ",Left:"ArrowLeft",Up:"ArrowUp",Right:"ArrowRight",Down:"ArrowDown",Del:"Delete",Win:"OS",Menu:"ContextMenu",Apps:"ContextMenu",Scroll:"ScrollLock",MozPrintableKey:"Unidentified"},Qi={8:"Backspace",9:"Tab",12:"Clear",13:"Enter",16:"Shift",17:"Control",18:"Alt",19:"Pause",20:"CapsLock",27:"Escape",32:" ",33:"PageUp",34:"PageDown",35:"End",36:"Home",37:"ArrowLeft",38:"ArrowUp",39:"ArrowRight",40:"ArrowDown",45:"Insert",46:"Delete",112:"F1",113:"F2",114:"F3",115:"F4",116:"F5",117:"F6",118:"F7",119:"F8",120:"F9",121:"F10",122:"F11",123:"F12",144:"NumLock",145:"ScrollLock",224:"Meta"},Uo={Alt:"altKey",Control:"ctrlKey",Meta:"metaKey",Shift:"shiftKey"};function n0(e){var t=this.nativeEvent;return t.getModifierState?t.getModifierState(e):(e=Uo[e])?!!t[e]:!1}function Ir(){return n0}var Eu=b({},No,{key:function(e){if(e.key){var t=Au[e.key]||e.key;if(t!=="Unidentified")return t}return e.type==="keypress"?(e=gl(e),e===13?"Enter":String.fromCharCode(e)):e.type==="keydown"||e.type==="keyup"?Qi[e.keyCode]||"Unidentified":""},code:0,location:0,ctrlKey:0,shiftKey:0,altKey:0,metaKey:0,repeat:0,locale:0,getModifierState:Ir,charCode:function(e){return e.type==="keypress"?gl(e):0},keyCode:function(e){return e.type==="keydown"||e.type==="keyup"?e.keyCode:0},which:function(e){return e.type==="keypress"?gl(e):e.type==="keydown"||e.type==="keyup"?e.keyCode:0}}),o0=Jt(Eu),Ru=b({},Zi,{pointerId:0,width:0,height:0,pressure:0,tangentialPressure:0,tiltX:0,tiltY:0,twist:0,pointerType:0,isPrimary:0}),l0=Jt(Ru),$s=b({},No,{touches:0,targetTouches:0,changedTouches:0,altKey:0,metaKey:0,ctrlKey:0,shiftKey:0,getModifierState:Ir}),s0=Jt($s),i0=b({},yl,{propertyName:0,elapsedTime:0,pseudoElement:0}),Nu=Jt(i0),Du=b({},Zi,{deltaX:function(e){return"deltaX"in e?e.deltaX:"wheelDeltaX"in e?-e.wheelDeltaX:0},deltaY:function(e){return"deltaY"in e?e.deltaY:"wheelDeltaY"in e?-e.wheelDeltaY:"wheelDelta"in e?-e.wheelDelta:0},deltaZ:0,deltaMode:0}),ds=Jt(Du),Jr=b({},yl,{newState:0,oldState:0}),$r=Jt(Jr),ec=[9,13,27,32],ei=ao&&"CompositionEvent"in window,ti=null;ao&&"documentMode"in document&&(ti=document.documentMode);var ku=ao&&"TextEvent"in window&&!ti,r0=ao&&(!ei||ti&&8<ti&&11>=ti),ms=" ",Ii=!1;function ai(e,t){switch(e){case"keyup":return ec.indexOf(t.keyCode)!==-1;case"keydown":return t.keyCode!==229;case"keypress":case"mousedown":case"focusout":return!0;default:return!1}}function c0(e){return e=e.detail,typeof e=="object"&&"data"in e?e.data:null}var Oo=!1;function Uu(e,t){switch(e){case"compositionend":return c0(t);case"keypress":return t.which!==32?null:(Ii=!0,ms);case"textInput":return e=t.data,e===ms&&Ii?null:e;default:return null}}function u0(e,t){if(Oo)return e==="compositionend"||!ei&&ai(e,t)?(e=hs(),Is=Wi=gn=null,Oo=!1,e):null;switch(e){case"paste":return null;case"keypress":if(!(t.ctrlKey||t.altKey||t.metaKey)||t.ctrlKey&&t.altKey){if(t.char&&1<t.char.length)return t.char;if(t.which)return String.fromCharCode(t.which)}return null;case"compositionend":return r0&&t.locale!=="ko"?null:t.data;default:return null}}var Ou={color:!0,date:!0,datetime:!0,"datetime-local":!0,email:!0,month:!0,number:!0,password:!0,range:!0,search:!0,tel:!0,text:!0,time:!0,url:!0,week:!0};function Ji(e){var t=e&&e.nodeName&&e.nodeName.toLowerCase();return t==="input"?!!Ou[e.type]:t==="textarea"}function $i(e,t,a,n){us?kn?kn.push(n):kn=[n]:us=n,t=O0(t,"onChange"),0<t.length&&(a=new Js("onChange","change",null,a,n),e.push({event:a,listeners:t}))}var bl=null,Ml=null;function tc(e){Nm(e,0)}function Sl(e){var t=fl(e);if(Jc(t))return e}function ni(e,t){if(e==="change")return t}var ac=!1;if(ao){var oi;if(ao){var yn="oninput"in document;if(!yn){var Ma=document.createElement("div");Ma.setAttribute("oninput","return;"),yn=typeof Ma.oninput=="function"}oi=yn}else oi=!1;ac=oi&&(!document.documentMode||9<document.documentMode)}function er(){bl&&(bl.detachEvent("onpropertychange",Bn),Ml=bl=null)}function Bn(e){if(e.propertyName==="value"&&Sl(Ml)){var t=[];$i(t,Ml,e,st(e)),Yr(tc,t)}}function li(e,t,a){e==="focusin"?(er(),bl=t,Ml=a,bl.attachEvent("onpropertychange",Bn)):e==="focusout"&&er()}function ps(e){if(e==="selectionchange"||e==="keyup"||e==="keydown")return Sl(Ml)}function Bu(e,t){if(e==="click")return Sl(t)}function nc(e,t){if(e==="input"||e==="change")return Sl(t)}function en(e,t){return e===t&&(e!==0||1/e===1/t)||e!==e&&t!==t}var Oa=typeof Object.is=="function"?Object.is:en;function Tl(e,t){if(Oa(e,t))return!0;if(typeof e!="object"||e===null||typeof t!="object"||t===null)return!1;var a=Object.keys(e),n=Object.keys(t);if(a.length!==n.length)return!1;for(n=0;n<a.length;n++){var i=a[n];if(!It.call(t,i)||!Oa(e[i],t[i]))return!1}return!0}function si(e){for(;e&&e.firstChild;)e=e.firstChild;return e}function tr(e,t){var a=si(e);e=0;for(var n;a;){if(a.nodeType===3){if(n=e+a.textContent.length,e<=t&&n>=t)return{node:a,offset:t-e};e=n}e:{for(;a;){if(a.nextSibling){a=a.nextSibling;break e}a=a.parentNode}a=void 0}a=si(a)}}function oc(e,t){return e&&t?e===t?!0:e&&e.nodeType===3?!1:t&&t.nodeType===3?oc(e,t.parentNode):"contains"in e?e.contains(t):e.compareDocumentPosition?!!(e.compareDocumentPosition(t)&16):!1:!1}function lc(e){e=e!=null&&e.ownerDocument!=null&&e.ownerDocument.defaultView!=null?e.ownerDocument.defaultView:window;for(var t=Ki(e.document);t instanceof e.HTMLIFrameElement;){try{var a=typeof t.contentWindow.location.href=="string"}catch{a=!1}if(a)e=t.contentWindow;else break;t=Ki(e.document)}return t}function ii(e){var t=e&&e.nodeName&&e.nodeName.toLowerCase();return t&&(t==="input"&&(e.type==="text"||e.type==="search"||e.type==="tel"||e.type==="url"||e.type==="password")||t==="textarea"||e.contentEditable==="true")}var sc=ao&&"documentMode"in document&&11>=document.documentMode,Za=null,ri=null,no=null,Cl=!1;function ar(e,t,a){var n=a.window===a?a.document:a.nodeType===9?a:a.ownerDocument;Cl||Za==null||Za!==Ki(n)||(n=Za,"selectionStart"in n&&ii(n)?n={start:n.selectionStart,end:n.selectionEnd}:(n=(n.ownerDocument&&n.ownerDocument.defaultView||window).getSelection(),n={anchorNode:n.anchorNode,anchorOffset:n.anchorOffset,focusNode:n.focusNode,focusOffset:n.focusOffset}),no&&Tl(no,n)||(no=n,n=O0(ri,"onSelect"),0<n.length&&(t=new Js("onSelect","select",null,t,a),e.push({event:t,listeners:n}),t.target=Za)))}function oo(e,t){var a={};return a[e.toLowerCase()]=t.toLowerCase(),a["Webkit"+e]="webkit"+t,a["Moz"+e]="moz"+t,a}var Bo={animationend:oo("Animation","AnimationEnd"),animationiteration:oo("Animation","AnimationIteration"),animationstart:oo("Animation","AnimationStart"),transitionrun:oo("Transition","TransitionRun"),transitionstart:oo("Transition","TransitionStart"),transitioncancel:oo("Transition","TransitionCancel"),transitionend:oo("Transition","TransitionEnd")},Hn={},f0={};ao&&(f0=document.createElement("div").style,"AnimationEvent"in window||(delete Bo.animationend.animation,delete Bo.animationiteration.animation,delete Bo.animationstart.animation),"TransitionEvent"in window||delete Bo.transitionend.transition);function _l(e){if(Hn[e])return Hn[e];if(!Bo[e])return e;var t=Bo[e],a;for(a in t)if(t.hasOwnProperty(a)&&a in f0)return Hn[e]=t[a];return e}var nr=_l("animationend"),ic=_l("animationiteration"),rc=_l("animationstart"),Hu=_l("transitionrun"),ci=_l("transitionstart"),Lu=_l("transitioncancel"),cc=_l("transitionend"),uc=new Map,ui="abort auxClick beforeToggle cancel canPlay canPlayThrough click close contextMenu copy cut drag dragEnd dragEnter dragExit dragLeave dragOver dragStart drop durationChange emptied encrypted ended error gotPointerCapture input invalid keyDown keyPress keyUp load loadedData loadedMetadata loadStart lostPointerCapture mouseDown mouseMove mouseOut mouseOver mouseUp paste pause play playing pointerCancel pointerDown pointerMove pointerOut pointerOver pointerUp progress rateChange reset resize seeked seeking stalled submit suspend timeUpdate touchCancel touchEnd touchStart volumeChange scroll toggle touchMove waiting wheel".split(" ");ui.push("scrollEnd");function xn(e,t){uc.set(e,t),eo(t,[e])}var fi=typeof reportError=="function"?reportError:function(e){if(typeof window=="object"&&typeof window.ErrorEvent=="function"){var t=new window.ErrorEvent("error",{bubbles:!0,cancelable:!0,message:typeof e=="object"&&e!==null&&typeof e.message=="string"?String(e.message):String(e),error:e});if(!window.dispatchEvent(t))return}else if(typeof process=="object"&&typeof process.emit=="function"){process.emit("uncaughtException",e);return}console.error(e)},Qa=[],vs=0,hi=0;function zl(){for(var e=vs,t=hi=vs=0;t<e;){var a=Qa[t];Qa[t++]=null;var n=Qa[t];Qa[t++]=null;var i=Qa[t];Qa[t++]=null;var u=Qa[t];if(Qa[t++]=null,n!==null&&i!==null){var p=n.pending;p===null?i.next=i:(i.next=p.next,p.next=i),n.pending=i}u!==0&&lr(a,i,u)}}function di(e,t,a,n){Qa[vs++]=e,Qa[vs++]=t,Qa[vs++]=a,Qa[vs++]=n,hi|=n,e.lanes|=n,e=e.alternate,e!==null&&(e.lanes|=n)}function or(e,t,a,n){return di(e,t,a,n),Al(e)}function lo(e,t){return di(e,null,null,t),Al(e)}function lr(e,t,a){e.lanes|=a;var n=e.alternate;n!==null&&(n.lanes|=a);for(var i=!1,u=e.return;u!==null;)u.childLanes|=a,n=u.alternate,n!==null&&(n.childLanes|=a),u.tag===22&&(e=u.stateNode,e===null||e._visibility&1||(i=!0)),e=u,u=u.return;return e.tag===3?(u=e.stateNode,i&&t!==null&&(i=31-da(a),e=u.hiddenUpdates,n=e[i],n===null?e[i]=[t]:n.push(t),t.lane=a|536870912),u):null}function Al(e){if(50<Ac)throw Ac=0,wf=null,Error(c(185));for(var t=e.return;t!==null;)e=t,t=e.return;return e.tag===3?e.stateNode:null}var wn={};function h0(e,t,a,n){this.tag=e,this.key=a,this.sibling=this.child=this.return=this.stateNode=this.type=this.elementType=null,this.index=0,this.refCleanup=this.ref=null,this.pendingProps=t,this.dependencies=this.memoizedState=this.updateQueue=this.memoizedProps=null,this.mode=n,this.subtreeFlags=this.flags=0,this.deletions=null,this.childLanes=this.lanes=0,this.alternate=null}function Sa(e,t,a,n){return new h0(e,t,a,n)}function gs(e){return e=e.prototype,!(!e||!e.isReactComponent)}function Ln(e,t){var a=e.alternate;return a===null?(a=Sa(e.tag,t,e.key,e.mode),a.elementType=e.elementType,a.type=e.type,a.stateNode=e.stateNode,a.alternate=e,e.alternate=a):(a.pendingProps=t,a.type=e.type,a.flags=0,a.subtreeFlags=0,a.deletions=null),a.flags=e.flags&65011712,a.childLanes=e.childLanes,a.lanes=e.lanes,a.child=e.child,a.memoizedProps=e.memoizedProps,a.memoizedState=e.memoizedState,a.updateQueue=e.updateQueue,t=e.dependencies,a.dependencies=t===null?null:{lanes:t.lanes,firstContext:t.firstContext},a.sibling=e.sibling,a.index=e.index,a.ref=e.ref,a.refCleanup=e.refCleanup,a}function mi(e,t){e.flags&=65011714;var a=e.alternate;return a===null?(e.childLanes=0,e.lanes=t,e.child=null,e.subtreeFlags=0,e.memoizedProps=null,e.memoizedState=null,e.updateQueue=null,e.dependencies=null,e.stateNode=null):(e.childLanes=a.childLanes,e.lanes=a.lanes,e.child=a.child,e.subtreeFlags=0,e.deletions=null,e.memoizedProps=a.memoizedProps,e.memoizedState=a.memoizedState,e.updateQueue=a.updateQueue,e.type=a.type,t=a.dependencies,e.dependencies=t===null?null:{lanes:t.lanes,firstContext:t.firstContext}),e}function El(e,t,a,n,i,u){var p=0;if(n=e,typeof e=="function")gs(e)&&(p=1);else if(typeof e=="string")p=Fv(e,a,F.current)?26:e==="html"||e==="head"||e==="body"?27:5;else e:switch(e){case J:return e=Sa(31,a,t,i),e.elementType=J,e.lanes=u,e;case L:return so(a.children,i,u,t);case S:p=8,i|=24;break;case j:return e=Sa(12,a,t,i|2),e.elementType=j,e.lanes=u,e;case $:return e=Sa(13,a,t,i),e.elementType=$,e.lanes=u,e;case Z:return e=Sa(19,a,t,i),e.elementType=Z,e.lanes=u,e;default:if(typeof e=="object"&&e!==null)switch(e.$$typeof){case k:p=10;break e;case P:p=9;break e;case _:p=11;break e;case le:p=14;break e;case W:p=16,n=null;break e}p=29,a=Error(c(130,e===null?"null":typeof e,"")),n=null}return t=Sa(p,a,t,i),t.elementType=e,t.type=n,t.lanes=u,t}function so(e,t,a,n){return e=Sa(7,e,n,t),e.lanes=a,e}function pi(e,t,a){return e=Sa(6,e,null,t),e.lanes=a,e}function vi(e){var t=Sa(18,null,null,0);return t.stateNode=e,t}function io(e,t,a){return t=Sa(4,e.children!==null?e.children:[],e.key,t),t.lanes=a,t.stateNode={containerInfo:e.containerInfo,pendingChildren:null,implementation:e.implementation},t}var sr=new WeakMap;function Ia(e,t){if(typeof e=="object"&&e!==null){var a=sr.get(e);return a!==void 0?a:(t={value:e,source:t,stack:Ft(t)},sr.set(e,t),t)}return{value:e,source:t,stack:Ft(t)}}var ys=[],jn=0,xs=null,gi=0,Ba=[],Ta=0,Fn=null,tn=1,qn="";function bn(e,t){ys[jn++]=gi,ys[jn++]=xs,xs=e,gi=t}function ir(e,t,a){Ba[Ta++]=tn,Ba[Ta++]=qn,Ba[Ta++]=Fn,Fn=e;var n=tn;e=qn;var i=32-da(n)-1;n&=~(1<<i),a+=1;var u=32-da(t)+i;if(30<u){var p=i-i%5;u=(n&(1<<p)-1).toString(32),n>>=p,i-=p,tn=1<<32-da(t)+i|a<<i|n,qn=u+e}else tn=1<<u|a<<i|n,qn=e}function yi(e){e.return!==null&&(bn(e,1),ir(e,1,0))}function rr(e){for(;e===xs;)xs=ys[--jn],ys[jn]=null,gi=ys[--jn],ys[jn]=null;for(;e===Fn;)Fn=Ba[--Ta],Ba[Ta]=null,qn=Ba[--Ta],Ba[Ta]=null,tn=Ba[--Ta],Ba[Ta]=null}function fc(e,t){Ba[Ta++]=tn,Ba[Ta++]=qn,Ba[Ta++]=Fn,tn=t.id,qn=t.overflow,Fn=e}var ca=null,kt=null,ht=!1,Ho=null,an=!1,hc=Error(c(519));function ro(e){var t=Error(c(418,1<arguments.length&&arguments[1]!==void 0&&arguments[1]?"text":"HTML",""));throw Rl(Ia(t,e)),hc}function cr(e){var t=e.stateNode,a=e.type,n=e.memoizedProps;switch(t[la]=e,t[ga]=n,a){case"dialog":gt("cancel",t),gt("close",t);break;case"iframe":case"object":case"embed":gt("load",t);break;case"video":case"audio":for(a=0;a<Rc.length;a++)gt(Rc[a],t);break;case"source":gt("error",t);break;case"img":case"image":case"link":gt("error",t),gt("load",t);break;case"details":gt("toggle",t);break;case"input":gt("invalid",t),cs(t,n.value,n.defaultValue,n.checked,n.defaultChecked,n.type,n.name,!0);break;case"select":gt("invalid",t);break;case"textarea":gt("invalid",t),hl(t,n.value,n.defaultValue,n.children)}a=n.children,typeof a!="string"&&typeof a!="number"&&typeof a!="bigint"||t.textContent===""+a||n.suppressHydrationWarning===!0||Om(t.textContent,a)?(n.popover!=null&&(gt("beforetoggle",t),gt("toggle",t)),n.onScroll!=null&&gt("scroll",t),n.onScrollEnd!=null&&gt("scrollend",t),n.onClick!=null&&(t.onclick=to),t=!0):t=!1,t||ro(e,!0)}function xi(e){for(ca=e.return;ca;)switch(ca.tag){case 5:case 31:case 13:an=!1;return;case 27:case 3:an=!0;return;default:ca=ca.return}}function yt(e){if(e!==ca)return!1;if(!ht)return xi(e),ht=!0,!1;var t=e.tag,a;if((a=t!==3&&t!==27)&&((a=t===5)&&(a=e.type,a=!(a!=="form"&&a!=="button")||Of(e.type,e.memoizedProps)),a=!a),a&&kt&&ro(e),xi(e),t===13){if(e=e.memoizedState,e=e!==null?e.dehydrated:null,!e)throw Error(c(317));kt=Km(e)}else if(t===31){if(e=e.memoizedState,e=e!==null?e.dehydrated:null,!e)throw Error(c(317));kt=Km(e)}else t===27?(t=kt,Ns(e.type)?(e=Ff,Ff=null,kt=e):kt=t):kt=ca?Yn(e.stateNode.nextSibling):null;return!0}function Lo(){kt=ca=null,ht=!1}function ws(){var e=Ho;return e!==null&&(un===null?un=e:un.push.apply(un,e),Ho=null),e}function Rl(e){Ho===null?Ho=[e]:Ho.push(e)}var Mn=C(null),co=null,Gn=null;function Vn(e,t,a){me(Mn,t._currentValue),t._currentValue=a}function nn(e){e._currentValue=Mn.current,Q(Mn)}function wi(e,t,a){for(;e!==null;){var n=e.alternate;if((e.childLanes&t)!==t?(e.childLanes|=t,n!==null&&(n.childLanes|=t)):n!==null&&(n.childLanes&t)!==t&&(n.childLanes|=t),e===a)break;e=e.return}}function ur(e,t,a,n){var i=e.child;for(i!==null&&(i.return=e);i!==null;){var u=i.dependencies;if(u!==null){var p=i.child;u=u.firstContext;e:for(;u!==null;){var w=u;u=i;for(var V=0;V<t.length;V++)if(w.context===t[V]){u.lanes|=a,w=u.alternate,w!==null&&(w.lanes|=a),wi(u.return,a,e),n||(p=null);break e}u=w.next}}else if(i.tag===18){if(p=i.return,p===null)throw Error(c(341));p.lanes|=a,u=p.alternate,u!==null&&(u.lanes|=a),wi(p,a,e),p=null}else p=i.child;if(p!==null)p.return=i;else for(p=i;p!==null;){if(p===e){p=null;break}if(i=p.sibling,i!==null){i.return=p.return,p=i;break}p=p.return}i=p}}function Kn(e,t,a,n){e=null;for(var i=t,u=!1;i!==null;){if(!u){if((i.flags&524288)!==0)u=!0;else if((i.flags&262144)!==0)break}if(i.tag===10){var p=i.alternate;if(p===null)throw Error(c(387));if(p=p.memoizedProps,p!==null){var w=i.type;Oa(i.pendingProps.value,p.value)||(e!==null?e.push(w):e=[w])}}else if(i===Ee.current){if(p=i.alternate,p===null)throw Error(c(387));p.memoizedState.memoizedState!==i.memoizedState.memoizedState&&(e!==null?e.push(Oc):e=[Oc])}i=i.return}e!==null&&ur(t,e,a,n),t.flags|=262144}function jo(e){for(e=e.firstContext;e!==null;){if(!Oa(e.context._currentValue,e.memoizedValue))return!0;e=e.next}return!1}function on(e){co=e,Gn=null,e=e.dependencies,e!==null&&(e.firstContext=null)}function ma(e){return dc(co,e)}function bs(e,t){return co===null&&on(e),dc(e,t)}function dc(e,t){var a=t._currentValue;if(t={context:t,memoizedValue:a,next:null},Gn===null){if(e===null)throw Error(c(308));Gn=t,e.dependencies={lanes:0,firstContext:t},e.flags|=524288}else Gn=Gn.next=t;return a}var d0=typeof AbortController<"u"?AbortController:function(){var e=[],t=this.signal={aborted:!1,addEventListener:function(a,n){e.push(n)}};this.abort=function(){t.aborted=!0,e.forEach(function(a){return a()})}},Fo=o.unstable_scheduleCallback,qo=o.unstable_NormalPriority,Wt={$$typeof:k,Consumer:null,Provider:null,_currentValue:null,_currentValue2:null,_threadCount:0};function fr(){return{controller:new d0,data:new Map,refCount:0}}function Go(e){e.refCount--,e.refCount===0&&Fo(qo,function(){e.controller.abort()})}var Nl=null,Vo=0,Dl=0,kl=null;function hr(e,t){if(Nl===null){var a=Nl=[];Vo=0,Dl=_f(),kl={status:"pending",value:void 0,then:function(n){a.push(n)}}}return Vo++,t.then(mc,mc),t}function mc(){if(--Vo===0&&Nl!==null){kl!==null&&(kl.status="fulfilled");var e=Nl;Nl=null,Dl=0,kl=null;for(var t=0;t<e.length;t++)(0,e[t])()}}function ju(e,t){var a=[],n={status:"pending",value:null,reason:null,then:function(i){a.push(i)}};return e.then(function(){n.status="fulfilled",n.value=t;for(var i=0;i<a.length;i++)(0,a[i])(t)},function(i){for(n.status="rejected",n.reason=i,i=0;i<a.length;i++)(0,a[i])(void 0)}),n}var bi=U.S;U.S=function(e,t){lm=Et(),typeof t=="object"&&t!==null&&typeof t.then=="function"&&hr(e,t),bi!==null&&bi(e,t)};var Ko=C(null);function dr(){var e=Ko.current;return e!==null?e:jt.pooledCache}function Po(e,t){t===null?me(Ko,Ko.current):me(Ko,t.pool)}function pc(){var e=dr();return e===null?null:{parent:Wt._currentValue,pool:e}}var Ul=Error(c(460)),vc=Error(c(474)),Ol=Error(c(542)),Ha={then:function(){}};function Mi(e){return e=e.status,e==="fulfilled"||e==="rejected"}function mr(e,t,a){switch(a=e[a],a===void 0?e.push(t):a!==t&&(t.then(to,to),t=a),t.status){case"fulfilled":return t.value;case"rejected":throw e=t.reason,pr(e),e;default:if(typeof t.status=="string")t.then(to,to);else{if(e=jt,e!==null&&100<e.shellSuspendCounter)throw Error(c(482));e=t,e.status="pending",e.then(function(n){if(t.status==="pending"){var i=t;i.status="fulfilled",i.value=n}},function(n){if(t.status==="pending"){var i=t;i.status="rejected",i.reason=n}})}switch(t.status){case"fulfilled":return t.value;case"rejected":throw e=t.reason,pr(e),e}throw ya=t,Ul}}function Yo(e){try{var t=e._init;return t(e._payload)}catch(a){throw a!==null&&typeof a=="object"&&typeof a.then=="function"?(ya=a,Ul):a}}var ya=null;function gc(){if(ya===null)throw Error(c(459));var e=ya;return ya=null,e}function pr(e){if(e===Ul||e===Ol)throw Error(c(483))}var xa=null,Ms=0;function vr(e){var t=Ms;return Ms+=1,xa===null&&(xa=[]),mr(xa,e,t)}function Ss(e,t){t=t.props.ref,e.ref=t!==void 0?t:null}function Si(e,t){throw t.$$typeof===T?Error(c(525)):(e=Object.prototype.toString.call(t),Error(c(31,e==="[object Object]"?"object with keys {"+Object.keys(t).join(", ")+"}":e)))}function g(e){function t(ae,X){if(e){var re=ae.deletions;re===null?(ae.deletions=[X],ae.flags|=16):re.push(X)}}function a(ae,X){if(!e)return null;for(;X!==null;)t(ae,X),X=X.sibling;return null}function n(ae){for(var X=new Map;ae!==null;)ae.key!==null?X.set(ae.key,ae):X.set(ae.index,ae),ae=ae.sibling;return X}function i(ae,X){return ae=Ln(ae,X),ae.index=0,ae.sibling=null,ae}function u(ae,X,re){return ae.index=re,e?(re=ae.alternate,re!==null?(re=re.index,re<X?(ae.flags|=67108866,X):re):(ae.flags|=67108866,X)):(ae.flags|=1048576,X)}function p(ae){return e&&ae.alternate===null&&(ae.flags|=67108866),ae}function w(ae,X,re,Ae){return X===null||X.tag!==6?(X=pi(re,ae.mode,Ae),X.return=ae,X):(X=i(X,re),X.return=ae,X)}function V(ae,X,re,Ae){var $e=re.type;return $e===L?Te(ae,X,re.props.children,Ae,re.key):X!==null&&(X.elementType===$e||typeof $e=="object"&&$e!==null&&$e.$$typeof===W&&Yo($e)===X.type)?(X=i(X,re.props),Ss(X,re),X.return=ae,X):(X=El(re.type,re.key,re.props,null,ae.mode,Ae),Ss(X,re),X.return=ae,X)}function ce(ae,X,re,Ae){return X===null||X.tag!==4||X.stateNode.containerInfo!==re.containerInfo||X.stateNode.implementation!==re.implementation?(X=io(re,ae.mode,Ae),X.return=ae,X):(X=i(X,re.children||[]),X.return=ae,X)}function Te(ae,X,re,Ae,$e){return X===null||X.tag!==7?(X=so(re,ae.mode,Ae,$e),X.return=ae,X):(X=i(X,re),X.return=ae,X)}function Re(ae,X,re){if(typeof X=="string"&&X!==""||typeof X=="number"||typeof X=="bigint")return X=pi(""+X,ae.mode,re),X.return=ae,X;if(typeof X=="object"&&X!==null){switch(X.$$typeof){case A:return re=El(X.type,X.key,X.props,null,ae.mode,re),Ss(re,X),re.return=ae,re;case R:return X=io(X,ae.mode,re),X.return=ae,X;case W:return X=Yo(X),Re(ae,X,re)}if(ne(X)||G(X))return X=so(X,ae.mode,re,null),X.return=ae,X;if(typeof X.then=="function")return Re(ae,vr(X),re);if(X.$$typeof===k)return Re(ae,bs(ae,X),re);Si(ae,X)}return null}function de(ae,X,re,Ae){var $e=X!==null?X.key:null;if(typeof re=="string"&&re!==""||typeof re=="number"||typeof re=="bigint")return $e!==null?null:w(ae,X,""+re,Ae);if(typeof re=="object"&&re!==null){switch(re.$$typeof){case A:return re.key===$e?V(ae,X,re,Ae):null;case R:return re.key===$e?ce(ae,X,re,Ae):null;case W:return re=Yo(re),de(ae,X,re,Ae)}if(ne(re)||G(re))return $e!==null?null:Te(ae,X,re,Ae,null);if(typeof re.then=="function")return de(ae,X,vr(re),Ae);if(re.$$typeof===k)return de(ae,X,bs(ae,re),Ae);Si(ae,re)}return null}function ge(ae,X,re,Ae,$e){if(typeof Ae=="string"&&Ae!==""||typeof Ae=="number"||typeof Ae=="bigint")return ae=ae.get(re)||null,w(X,ae,""+Ae,$e);if(typeof Ae=="object"&&Ae!==null){switch(Ae.$$typeof){case A:return ae=ae.get(Ae.key===null?re:Ae.key)||null,V(X,ae,Ae,$e);case R:return ae=ae.get(Ae.key===null?re:Ae.key)||null,ce(X,ae,Ae,$e);case W:return Ae=Yo(Ae),ge(ae,X,re,Ae,$e)}if(ne(Ae)||G(Ae))return ae=ae.get(re)||null,Te(X,ae,Ae,$e,null);if(typeof Ae.then=="function")return ge(ae,X,re,vr(Ae),$e);if(Ae.$$typeof===k)return ge(ae,X,re,bs(X,Ae),$e);Si(X,Ae)}return null}function Ze(ae,X,re,Ae){for(var $e=null,_t=null,Ie=X,ut=X=0,bt=null;Ie!==null&&ut<re.length;ut++){Ie.index>ut?(bt=Ie,Ie=null):bt=Ie.sibling;var zt=de(ae,Ie,re[ut],Ae);if(zt===null){Ie===null&&(Ie=bt);break}e&&Ie&&zt.alternate===null&&t(ae,Ie),X=u(zt,X,ut),_t===null?$e=zt:_t.sibling=zt,_t=zt,Ie=bt}if(ut===re.length)return a(ae,Ie),ht&&bn(ae,ut),$e;if(Ie===null){for(;ut<re.length;ut++)Ie=Re(ae,re[ut],Ae),Ie!==null&&(X=u(Ie,X,ut),_t===null?$e=Ie:_t.sibling=Ie,_t=Ie);return ht&&bn(ae,ut),$e}for(Ie=n(Ie);ut<re.length;ut++)bt=ge(Ie,ae,ut,re[ut],Ae),bt!==null&&(e&&bt.alternate!==null&&Ie.delete(bt.key===null?ut:bt.key),X=u(bt,X,ut),_t===null?$e=bt:_t.sibling=bt,_t=bt);return e&&Ie.forEach(function(Bs){return t(ae,Bs)}),ht&&bn(ae,ut),$e}function at(ae,X,re,Ae){if(re==null)throw Error(c(151));for(var $e=null,_t=null,Ie=X,ut=X=0,bt=null,zt=re.next();Ie!==null&&!zt.done;ut++,zt=re.next()){Ie.index>ut?(bt=Ie,Ie=null):bt=Ie.sibling;var Bs=de(ae,Ie,zt.value,Ae);if(Bs===null){Ie===null&&(Ie=bt);break}e&&Ie&&Bs.alternate===null&&t(ae,Ie),X=u(Bs,X,ut),_t===null?$e=Bs:_t.sibling=Bs,_t=Bs,Ie=bt}if(zt.done)return a(ae,Ie),ht&&bn(ae,ut),$e;if(Ie===null){for(;!zt.done;ut++,zt=re.next())zt=Re(ae,zt.value,Ae),zt!==null&&(X=u(zt,X,ut),_t===null?$e=zt:_t.sibling=zt,_t=zt);return ht&&bn(ae,ut),$e}for(Ie=n(Ie);!zt.done;ut++,zt=re.next())zt=ge(Ie,ae,ut,zt.value,Ae),zt!==null&&(e&&zt.alternate!==null&&Ie.delete(zt.key===null?ut:zt.key),X=u(zt,X,ut),_t===null?$e=zt:_t.sibling=zt,_t=zt);return e&&Ie.forEach(function(Iv){return t(ae,Iv)}),ht&&bn(ae,ut),$e}function Ht(ae,X,re,Ae){if(typeof re=="object"&&re!==null&&re.type===L&&re.key===null&&(re=re.props.children),typeof re=="object"&&re!==null){switch(re.$$typeof){case A:e:{for(var $e=re.key;X!==null;){if(X.key===$e){if($e=re.type,$e===L){if(X.tag===7){a(ae,X.sibling),Ae=i(X,re.props.children),Ae.return=ae,ae=Ae;break e}}else if(X.elementType===$e||typeof $e=="object"&&$e!==null&&$e.$$typeof===W&&Yo($e)===X.type){a(ae,X.sibling),Ae=i(X,re.props),Ss(Ae,re),Ae.return=ae,ae=Ae;break e}a(ae,X);break}else t(ae,X);X=X.sibling}re.type===L?(Ae=so(re.props.children,ae.mode,Ae,re.key),Ae.return=ae,ae=Ae):(Ae=El(re.type,re.key,re.props,null,ae.mode,Ae),Ss(Ae,re),Ae.return=ae,ae=Ae)}return p(ae);case R:e:{for($e=re.key;X!==null;){if(X.key===$e)if(X.tag===4&&X.stateNode.containerInfo===re.containerInfo&&X.stateNode.implementation===re.implementation){a(ae,X.sibling),Ae=i(X,re.children||[]),Ae.return=ae,ae=Ae;break e}else{a(ae,X);break}else t(ae,X);X=X.sibling}Ae=io(re,ae.mode,Ae),Ae.return=ae,ae=Ae}return p(ae);case W:return re=Yo(re),Ht(ae,X,re,Ae)}if(ne(re))return Ze(ae,X,re,Ae);if(G(re)){if($e=G(re),typeof $e!="function")throw Error(c(150));return re=$e.call(re),at(ae,X,re,Ae)}if(typeof re.then=="function")return Ht(ae,X,vr(re),Ae);if(re.$$typeof===k)return Ht(ae,X,bs(ae,re),Ae);Si(ae,re)}return typeof re=="string"&&re!==""||typeof re=="number"||typeof re=="bigint"?(re=""+re,X!==null&&X.tag===6?(a(ae,X.sibling),Ae=i(X,re),Ae.return=ae,ae=Ae):(a(ae,X),Ae=pi(re,ae.mode,Ae),Ae.return=ae,ae=Ae),p(ae)):a(ae,X)}return function(ae,X,re,Ae){try{Ms=0;var $e=Ht(ae,X,re,Ae);return xa=null,$e}catch(Ie){if(Ie===Ul||Ie===Ol)throw Ie;var _t=Sa(29,Ie,null,ae.mode);return _t.lanes=Ae,_t.return=ae,_t}finally{}}}var y=g(!0),M=g(!1),z=!1;function O(e){e.updateQueue={baseState:e.memoizedState,firstBaseUpdate:null,lastBaseUpdate:null,shared:{pending:null,lanes:0,hiddenCallbacks:null},callbacks:null}}function q(e,t){e=e.updateQueue,t.updateQueue===e&&(t.updateQueue={baseState:e.baseState,firstBaseUpdate:e.firstBaseUpdate,lastBaseUpdate:e.lastBaseUpdate,shared:e.shared,callbacks:null})}function D(e){return{lane:e,tag:0,payload:null,callback:null,next:null}}function H(e,t,a){var n=e.updateQueue;if(n===null)return null;if(n=n.shared,(At&2)!==0){var i=n.pending;return i===null?t.next=t:(t.next=i.next,i.next=t),n.pending=t,t=Al(e),lr(e,null,a),t}return di(e,n,t,a),Al(e)}function Y(e,t,a){if(t=t.updateQueue,t!==null&&(t=t.shared,(a&4194048)!==0)){var n=t.lanes;n&=e.pendingLanes,a|=n,t.lanes=a,Li(e,a)}}function te(e,t){var a=e.updateQueue,n=e.alternate;if(n!==null&&(n=n.updateQueue,a===n)){var i=null,u=null;if(a=a.firstBaseUpdate,a!==null){do{var p={lane:a.lane,tag:a.tag,payload:a.payload,callback:null,next:null};u===null?i=u=p:u=u.next=p,a=a.next}while(a!==null);u===null?i=u=t:u=u.next=t}else i=u=t;a={baseState:n.baseState,firstBaseUpdate:i,lastBaseUpdate:u,shared:n.shared,callbacks:n.callbacks},e.updateQueue=a;return}e=a.lastBaseUpdate,e===null?a.firstBaseUpdate=t:e.next=t,a.lastBaseUpdate=t}var ie=!1;function fe(){if(ie){var e=kl;if(e!==null)throw e}}function xe(e,t,a,n){ie=!1;var i=e.updateQueue;z=!1;var u=i.firstBaseUpdate,p=i.lastBaseUpdate,w=i.shared.pending;if(w!==null){i.shared.pending=null;var V=w,ce=V.next;V.next=null,p===null?u=ce:p.next=ce,p=V;var Te=e.alternate;Te!==null&&(Te=Te.updateQueue,w=Te.lastBaseUpdate,w!==p&&(w===null?Te.firstBaseUpdate=ce:w.next=ce,Te.lastBaseUpdate=V))}if(u!==null){var Re=i.baseState;p=0,Te=ce=V=null,w=u;do{var de=w.lane&-536870913,ge=de!==w.lane;if(ge?(wt&de)===de:(n&de)===de){de!==0&&de===Dl&&(ie=!0),Te!==null&&(Te=Te.next={lane:0,tag:w.tag,payload:w.payload,callback:null,next:null});e:{var Ze=e,at=w;de=t;var Ht=a;switch(at.tag){case 1:if(Ze=at.payload,typeof Ze=="function"){Re=Ze.call(Ht,Re,de);break e}Re=Ze;break e;case 3:Ze.flags=Ze.flags&-65537|128;case 0:if(Ze=at.payload,de=typeof Ze=="function"?Ze.call(Ht,Re,de):Ze,de==null)break e;Re=b({},Re,de);break e;case 2:z=!0}}de=w.callback,de!==null&&(e.flags|=64,ge&&(e.flags|=8192),ge=i.callbacks,ge===null?i.callbacks=[de]:ge.push(de))}else ge={lane:de,tag:w.tag,payload:w.payload,callback:w.callback,next:null},Te===null?(ce=Te=ge,V=Re):Te=Te.next=ge,p|=de;if(w=w.next,w===null){if(w=i.shared.pending,w===null)break;ge=w,w=ge.next,ge.next=null,i.lastBaseUpdate=ge,i.shared.pending=null}}while(!0);Te===null&&(V=Re),i.baseState=V,i.firstBaseUpdate=ce,i.lastBaseUpdate=Te,u===null&&(i.shared.lanes=0),_s|=p,e.lanes=p,e.memoizedState=Re}}function he(e,t){if(typeof e!="function")throw Error(c(191,e));e.call(t)}function we(e,t){var a=e.callbacks;if(a!==null)for(e.callbacks=null,e=0;e<a.length;e++)he(a[e],t)}var _e=C(null),Ce=C(0);function He(e,t){e=Vl,me(Ce,e),me(_e,t),Vl=e|t.baseLanes}function qe(){me(Ce,Vl),me(_e,_e.current)}function Oe(){Vl=Ce.current,Q(_e),Q(Ce)}var Le=C(null),je=null;function Ue(e){var t=e.alternate;me(Se,Se.current&1),me(Le,e),je===null&&(t===null||_e.current!==null||t.memoizedState!==null)&&(je=e)}function Ge(e){me(Se,Se.current),me(Le,e),je===null&&(je=e)}function Ye(e){e.tag===22?(me(Se,Se.current),me(Le,e),je===null&&(je=e)):Ne()}function Ne(){me(Se,Se.current),me(Le,Le.current)}function ze(e){Q(Le),je===e&&(je=null),Q(Se)}var Se=C(0);function Be(e){for(var t=e;t!==null;){if(t.tag===13){var a=t.memoizedState;if(a!==null&&(a=a.dehydrated,a===null||Lf(a)||jf(a)))return t}else if(t.tag===19&&(t.memoizedProps.revealOrder==="forwards"||t.memoizedProps.revealOrder==="backwards"||t.memoizedProps.revealOrder==="unstable_legacy-backwards"||t.memoizedProps.revealOrder==="together")){if((t.flags&128)!==0)return t}else if(t.child!==null){t.child.return=t,t=t.child;continue}if(t===e)break;for(;t.sibling===null;){if(t.return===null||t.return===e)return null;t=t.return}t.sibling.return=t.return,t=t.sibling}return null}var et=0,Fe=null,We=null,Qe=null,pt=!1,xt=!1,St=!1,Kt=0,Ut=0,Ot=null,pa=0;function Tt(){throw Error(c(321))}function La(e,t){if(t===null)return!1;for(var a=0;a<t.length&&a<e.length;a++)if(!Oa(e[a],t[a]))return!1;return!0}function Ca(e,t,a,n,i,u){return et=u,Fe=t,t.memoizedState=null,t.updateQueue=null,t.lanes=0,U.H=e===null||e.memoizedState===null?vd:Xu,St=!1,u=a(n,i),St=!1,xt&&(u=ln(t,a,n,i)),ja(e),u}function ja(e){U.H=xc;var t=We!==null&&We.next!==null;if(et=0,Qe=We=Fe=null,pt=!1,Ut=0,Ot=null,t)throw Error(c(300));e===null||ua||(e=e.dependencies,e!==null&&jo(e)&&(ua=!0))}function ln(e,t,a,n){Fe=e;var i=0;do{if(xt&&(Ot=null),Ut=0,xt=!1,25<=i)throw Error(c(301));if(i+=1,Qe=We=null,e.updateQueue!=null){var u=e.updateQueue;u.lastEffect=null,u.events=null,u.stores=null,u.memoCache!=null&&(u.memoCache.index=0)}U.H=gd,u=t(a,n)}while(xt);return u}function Bl(){var e=U.H,t=e.useState()[0];return t=typeof t.then=="function"?Xo(t):t,e=e.useState()[0],(We!==null?We.memoizedState:null)!==e&&(Fe.flags|=1024),t}function Pn(){var e=Kt!==0;return Kt=0,e}function Wo(e,t,a){t.updateQueue=e.updateQueue,t.flags&=-2053,e.lanes&=~a}function Fa(e){if(pt){for(e=e.memoizedState;e!==null;){var t=e.queue;t!==null&&(t.pending=null),e=e.next}pt=!1}et=0,Qe=We=Fe=null,xt=!1,Ut=Kt=0,Ot=null}function qt(){var e={memoizedState:null,baseState:null,baseQueue:null,queue:null,next:null};return Qe===null?Fe.memoizedState=Qe=e:Qe=Qe.next=e,Qe}function Gt(){if(We===null){var e=Fe.alternate;e=e!==null?e.memoizedState:null}else e=We.next;var t=Qe===null?Fe.memoizedState:Qe.next;if(t!==null)Qe=t,We=e;else{if(e===null)throw Fe.alternate===null?Error(c(467)):Error(c(310));We=e,e={memoizedState:We.memoizedState,baseState:We.baseState,baseQueue:We.baseQueue,queue:We.queue,next:null},Qe===null?Fe.memoizedState=Qe=e:Qe=Qe.next=e}return Qe}function Ti(){return{lastEffect:null,events:null,stores:null,memoCache:null}}function Xo(e){var t=Ut;return Ut+=1,Ot===null&&(Ot=[]),e=mr(Ot,e,t),t=Fe,(Qe===null?t.memoizedState:Qe.next)===null&&(t=t.alternate,U.H=t===null||t.memoizedState===null?vd:Xu),e}function uo(e){if(e!==null&&typeof e=="object"){if(typeof e.then=="function")return Xo(e);if(e.$$typeof===k)return ma(e)}throw Error(c(438,String(e)))}function Zo(e){var t=null,a=Fe.updateQueue;if(a!==null&&(t=a.memoCache),t==null){var n=Fe.alternate;n!==null&&(n=n.updateQueue,n!==null&&(n=n.memoCache,n!=null&&(t={data:n.data.map(function(i){return i.slice()}),index:0})))}if(t==null&&(t={data:[],index:0}),a===null&&(a=Ti(),Fe.updateQueue=a),a.memoCache=t,a=t.data[t.index],a===void 0)for(a=t.data[t.index]=Array(e),n=0;n<e;n++)a[n]=ye;return t.index++,a}function qa(e,t){return typeof t=="function"?t(e):t}function fo(e){var t=Gt();return Ci(t,We,e)}function Ci(e,t,a){var n=e.queue;if(n===null)throw Error(c(311));n.lastRenderedReducer=a;var i=e.baseQueue,u=n.pending;if(u!==null){if(i!==null){var p=i.next;i.next=u.next,u.next=p}t.baseQueue=i=u,n.pending=null}if(u=e.baseState,i===null)e.memoizedState=u;else{t=i.next;var w=p=null,V=null,ce=t,Te=!1;do{var Re=ce.lane&-536870913;if(Re!==ce.lane?(wt&Re)===Re:(et&Re)===Re){var de=ce.revertLane;if(de===0)V!==null&&(V=V.next={lane:0,revertLane:0,gesture:null,action:ce.action,hasEagerState:ce.hasEagerState,eagerState:ce.eagerState,next:null}),Re===Dl&&(Te=!0);else if((et&de)===de){ce=ce.next,de===Dl&&(Te=!0);continue}else Re={lane:0,revertLane:ce.revertLane,gesture:null,action:ce.action,hasEagerState:ce.hasEagerState,eagerState:ce.eagerState,next:null},V===null?(w=V=Re,p=u):V=V.next=Re,Fe.lanes|=de,_s|=de;Re=ce.action,St&&a(u,Re),u=ce.hasEagerState?ce.eagerState:a(u,Re)}else de={lane:Re,revertLane:ce.revertLane,gesture:ce.gesture,action:ce.action,hasEagerState:ce.hasEagerState,eagerState:ce.eagerState,next:null},V===null?(w=V=de,p=u):V=V.next=de,Fe.lanes|=Re,_s|=Re;ce=ce.next}while(ce!==null&&ce!==t);if(V===null?p=u:V.next=w,!Oa(u,e.memoizedState)&&(ua=!0,Te&&(a=kl,a!==null)))throw a;e.memoizedState=u,e.baseState=p,e.baseQueue=V,n.lastRenderedState=u}return i===null&&(n.lanes=0),[e.memoizedState,n.dispatch]}function gr(e){var t=Gt(),a=t.queue;if(a===null)throw Error(c(311));a.lastRenderedReducer=e;var n=a.dispatch,i=a.pending,u=t.memoizedState;if(i!==null){a.pending=null;var p=i=i.next;do u=e(u,p.action),p=p.next;while(p!==i);Oa(u,t.memoizedState)||(ua=!0),t.memoizedState=u,t.baseQueue===null&&(t.baseState=u),a.lastRenderedState=u}return[u,n]}function ho(e,t,a){var n=Fe,i=Gt(),u=ht;if(u){if(a===void 0)throw Error(c(407));a=a()}else a=t();var p=!Oa((We||i).memoizedState,a);if(p&&(i.memoizedState=a,ua=!0),i=i.queue,Gu(jh.bind(null,n,i,e),[e]),i.getSnapshot!==t||p||Qe!==null&&Qe.memoizedState.tag&1){if(n.flags|=2048,wr(9,{destroy:void 0},xr.bind(null,n,i,a,t),null),jt===null)throw Error(c(349));u||(et&127)!==0||yr(n,t,a)}return a}function yr(e,t,a){e.flags|=16384,e={getSnapshot:t,value:a},t=Fe.updateQueue,t===null?(t=Ti(),Fe.updateQueue=t,t.stores=[e]):(a=t.stores,a===null?t.stores=[e]:a.push(e))}function xr(e,t,a,n){t.value=a,t.getSnapshot=n,Fh(t)&&qh(e)}function jh(e,t,a){return a(function(){Fh(t)&&qh(e)})}function Fh(e){var t=e.getSnapshot;e=e.value;try{var a=t();return!Oa(e,a)}catch{return!0}}function qh(e){var t=lo(e,2);t!==null&&fn(t,e,2)}function Fu(e){var t=qt();if(typeof e=="function"){var a=e;if(e=a(),St){vn(!0);try{a()}finally{vn(!1)}}}return t.memoizedState=t.baseState=e,t.queue={pending:null,lanes:0,dispatch:null,lastRenderedReducer:qa,lastRenderedState:e},t}function Gh(e,t,a,n){return e.baseState=a,Ci(e,We,typeof n=="function"?n:qa)}function Vp(e,t,a,n,i){if(v0(e))throw Error(c(485));if(e=t.action,e!==null){var u={payload:i,action:e,next:null,isTransition:!0,status:"pending",value:null,reason:null,listeners:[],then:function(p){u.listeners.push(p)}};U.T!==null?a(!0):u.isTransition=!1,n(u),a=t.pending,a===null?(u.next=t.pending=u,Vh(t,u)):(u.next=a.next,t.pending=a.next=u)}}function Vh(e,t){var a=t.action,n=t.payload,i=e.state;if(t.isTransition){var u=U.T,p={};U.T=p;try{var w=a(i,n),V=U.S;V!==null&&V(p,w),Kh(e,t,w)}catch(ce){qu(e,t,ce)}finally{u!==null&&p.types!==null&&(u.types=p.types),U.T=u}}else try{u=a(i,n),Kh(e,t,u)}catch(ce){qu(e,t,ce)}}function Kh(e,t,a){a!==null&&typeof a=="object"&&typeof a.then=="function"?a.then(function(n){Ph(e,t,n)},function(n){return qu(e,t,n)}):Ph(e,t,a)}function Ph(e,t,a){t.status="fulfilled",t.value=a,Yh(t),e.state=a,t=e.pending,t!==null&&(a=t.next,a===t?e.pending=null:(a=a.next,t.next=a,Vh(e,a)))}function qu(e,t,a){var n=e.pending;if(e.pending=null,n!==null){n=n.next;do t.status="rejected",t.reason=a,Yh(t),t=t.next;while(t!==n)}e.action=null}function Yh(e){e=e.listeners;for(var t=0;t<e.length;t++)(0,e[t])()}function Wh(e,t){return t}function Xh(e,t){if(ht){var a=jt.formState;if(a!==null){e:{var n=Fe;if(ht){if(kt){t:{for(var i=kt,u=an;i.nodeType!==8;){if(!u){i=null;break t}if(i=Yn(i.nextSibling),i===null){i=null;break t}}u=i.data,i=u==="F!"||u==="F"?i:null}if(i){kt=Yn(i.nextSibling),n=i.data==="F!";break e}}ro(n)}n=!1}n&&(t=a[0])}}return a=qt(),a.memoizedState=a.baseState=t,n={pending:null,lanes:0,dispatch:null,lastRenderedReducer:Wh,lastRenderedState:t},a.queue=n,a=dd.bind(null,Fe,n),n.dispatch=a,n=Fu(!1),u=Wu.bind(null,Fe,!1,n.queue),n=qt(),i={state:t,dispatch:null,action:e,pending:null},n.queue=i,a=Vp.bind(null,Fe,i,u,a),i.dispatch=a,n.memoizedState=e,[t,a,!1]}function Zh(e){var t=Gt();return Qh(t,We,e)}function Qh(e,t,a){if(t=Ci(e,t,Wh)[0],e=fo(qa)[0],typeof t=="object"&&t!==null&&typeof t.then=="function")try{var n=Xo(t)}catch(p){throw p===Ul?Ol:p}else n=t;t=Gt();var i=t.queue,u=i.dispatch;return a!==t.memoizedState&&(Fe.flags|=2048,wr(9,{destroy:void 0},Kp.bind(null,i,a),null)),[n,u,e]}function Kp(e,t){e.action=t}function Ih(e){var t=Gt(),a=We;if(a!==null)return Qh(t,a,e);Gt(),t=t.memoizedState,a=Gt();var n=a.queue.dispatch;return a.memoizedState=e,[t,n,!1]}function wr(e,t,a,n){return e={tag:e,create:a,deps:n,inst:t,next:null},t=Fe.updateQueue,t===null&&(t=Ti(),Fe.updateQueue=t),a=t.lastEffect,a===null?t.lastEffect=e.next=e:(n=a.next,a.next=e,e.next=n,t.lastEffect=e),e}function Jh(){return Gt().memoizedState}function m0(e,t,a,n){var i=qt();Fe.flags|=e,i.memoizedState=wr(1|t,{destroy:void 0},a,n===void 0?null:n)}function p0(e,t,a,n){var i=Gt();n=n===void 0?null:n;var u=i.memoizedState.inst;We!==null&&n!==null&&La(n,We.memoizedState.deps)?i.memoizedState=wr(t,u,a,n):(Fe.flags|=e,i.memoizedState=wr(1|t,u,a,n))}function $h(e,t){m0(8390656,8,e,t)}function Gu(e,t){p0(2048,8,e,t)}function Pp(e){Fe.flags|=4;var t=Fe.updateQueue;if(t===null)t=Ti(),Fe.updateQueue=t,t.events=[e];else{var a=t.events;a===null?t.events=[e]:a.push(e)}}function ed(e){var t=Gt().memoizedState;return Pp({ref:t,nextImpl:e}),function(){if((At&2)!==0)throw Error(c(440));return t.impl.apply(void 0,arguments)}}function td(e,t){return p0(4,2,e,t)}function ad(e,t){return p0(4,4,e,t)}function nd(e,t){if(typeof t=="function"){e=e();var a=t(e);return function(){typeof a=="function"?a():t(null)}}if(t!=null)return e=e(),t.current=e,function(){t.current=null}}function od(e,t,a){a=a!=null?a.concat([e]):null,p0(4,4,nd.bind(null,t,e),a)}function Vu(){}function ld(e,t){var a=Gt();t=t===void 0?null:t;var n=a.memoizedState;return t!==null&&La(t,n[1])?n[0]:(a.memoizedState=[e,t],e)}function sd(e,t){var a=Gt();t=t===void 0?null:t;var n=a.memoizedState;if(t!==null&&La(t,n[1]))return n[0];if(n=e(),St){vn(!0);try{e()}finally{vn(!1)}}return a.memoizedState=[n,t],n}function Ku(e,t,a){return a===void 0||(et&1073741824)!==0&&(wt&261930)===0?e.memoizedState=t:(e.memoizedState=a,e=im(),Fe.lanes|=e,_s|=e,a)}function id(e,t,a,n){return Oa(a,t)?a:_e.current!==null?(e=Ku(e,a,n),Oa(e,t)||(ua=!0),e):(et&42)===0||(et&1073741824)!==0&&(wt&261930)===0?(ua=!0,e.memoizedState=a):(e=im(),Fe.lanes|=e,_s|=e,t)}function rd(e,t,a,n,i){var u=K.p;K.p=u!==0&&8>u?u:8;var p=U.T,w={};U.T=w,Wu(e,!1,t,a);try{var V=i(),ce=U.S;if(ce!==null&&ce(w,V),V!==null&&typeof V=="object"&&typeof V.then=="function"){var Te=ju(V,n);yc(e,t,Te,Cn(e))}else yc(e,t,n,Cn(e))}catch(Re){yc(e,t,{then:function(){},status:"rejected",reason:Re},Cn())}finally{K.p=u,p!==null&&w.types!==null&&(p.types=w.types),U.T=p}}function Yp(){}function Pu(e,t,a,n){if(e.tag!==5)throw Error(c(476));var i=cd(e).queue;rd(e,i,t,B,a===null?Yp:function(){return ud(e),a(n)})}function cd(e){var t=e.memoizedState;if(t!==null)return t;t={memoizedState:B,baseState:B,baseQueue:null,queue:{pending:null,lanes:0,dispatch:null,lastRenderedReducer:qa,lastRenderedState:B},next:null};var a={};return t.next={memoizedState:a,baseState:a,baseQueue:null,queue:{pending:null,lanes:0,dispatch:null,lastRenderedReducer:qa,lastRenderedState:a},next:null},e.memoizedState=t,e=e.alternate,e!==null&&(e.memoizedState=t),t}function ud(e){var t=cd(e);t.next===null&&(t=e.alternate.memoizedState),yc(e,t.next.queue,{},Cn())}function Yu(){return ma(Oc)}function fd(){return Gt().memoizedState}function hd(){return Gt().memoizedState}function Wp(e){for(var t=e.return;t!==null;){switch(t.tag){case 24:case 3:var a=Cn();e=D(a);var n=H(t,e,a);n!==null&&(fn(n,t,a),Y(n,t,a)),t={cache:fr()},e.payload=t;return}t=t.return}}function Xp(e,t,a){var n=Cn();a={lane:n,revertLane:0,gesture:null,action:a,hasEagerState:!1,eagerState:null,next:null},v0(e)?md(t,a):(a=or(e,t,a,n),a!==null&&(fn(a,e,n),pd(a,t,n)))}function dd(e,t,a){var n=Cn();yc(e,t,a,n)}function yc(e,t,a,n){var i={lane:n,revertLane:0,gesture:null,action:a,hasEagerState:!1,eagerState:null,next:null};if(v0(e))md(t,i);else{var u=e.alternate;if(e.lanes===0&&(u===null||u.lanes===0)&&(u=t.lastRenderedReducer,u!==null))try{var p=t.lastRenderedState,w=u(p,a);if(i.hasEagerState=!0,i.eagerState=w,Oa(w,p))return di(e,t,i,0),jt===null&&zl(),!1}catch{}finally{}if(a=or(e,t,i,n),a!==null)return fn(a,e,n),pd(a,t,n),!0}return!1}function Wu(e,t,a,n){if(n={lane:2,revertLane:_f(),gesture:null,action:n,hasEagerState:!1,eagerState:null,next:null},v0(e)){if(t)throw Error(c(479))}else t=or(e,a,n,2),t!==null&&fn(t,e,2)}function v0(e){var t=e.alternate;return e===Fe||t!==null&&t===Fe}function md(e,t){xt=pt=!0;var a=e.pending;a===null?t.next=t:(t.next=a.next,a.next=t),e.pending=t}function pd(e,t,a){if((a&4194048)!==0){var n=t.lanes;n&=e.pendingLanes,a|=n,t.lanes=a,Li(e,a)}}var xc={readContext:ma,use:uo,useCallback:Tt,useContext:Tt,useEffect:Tt,useImperativeHandle:Tt,useLayoutEffect:Tt,useInsertionEffect:Tt,useMemo:Tt,useReducer:Tt,useRef:Tt,useState:Tt,useDebugValue:Tt,useDeferredValue:Tt,useTransition:Tt,useSyncExternalStore:Tt,useId:Tt,useHostTransitionStatus:Tt,useFormState:Tt,useActionState:Tt,useOptimistic:Tt,useMemoCache:Tt,useCacheRefresh:Tt};xc.useEffectEvent=Tt;var vd={readContext:ma,use:uo,useCallback:function(e,t){return qt().memoizedState=[e,t===void 0?null:t],e},useContext:ma,useEffect:$h,useImperativeHandle:function(e,t,a){a=a!=null?a.concat([e]):null,m0(4194308,4,nd.bind(null,t,e),a)},useLayoutEffect:function(e,t){return m0(4194308,4,e,t)},useInsertionEffect:function(e,t){m0(4,2,e,t)},useMemo:function(e,t){var a=qt();t=t===void 0?null:t;var n=e();if(St){vn(!0);try{e()}finally{vn(!1)}}return a.memoizedState=[n,t],n},useReducer:function(e,t,a){var n=qt();if(a!==void 0){var i=a(t);if(St){vn(!0);try{a(t)}finally{vn(!1)}}}else i=t;return n.memoizedState=n.baseState=i,e={pending:null,lanes:0,dispatch:null,lastRenderedReducer:e,lastRenderedState:i},n.queue=e,e=e.dispatch=Xp.bind(null,Fe,e),[n.memoizedState,e]},useRef:function(e){var t=qt();return e={current:e},t.memoizedState=e},useState:function(e){e=Fu(e);var t=e.queue,a=dd.bind(null,Fe,t);return t.dispatch=a,[e.memoizedState,a]},useDebugValue:Vu,useDeferredValue:function(e,t){var a=qt();return Ku(a,e,t)},useTransition:function(){var e=Fu(!1);return e=rd.bind(null,Fe,e.queue,!0,!1),qt().memoizedState=e,[!1,e]},useSyncExternalStore:function(e,t,a){var n=Fe,i=qt();if(ht){if(a===void 0)throw Error(c(407));a=a()}else{if(a=t(),jt===null)throw Error(c(349));(wt&127)!==0||yr(n,t,a)}i.memoizedState=a;var u={value:a,getSnapshot:t};return i.queue=u,$h(jh.bind(null,n,u,e),[e]),n.flags|=2048,wr(9,{destroy:void 0},xr.bind(null,n,u,a,t),null),a},useId:function(){var e=qt(),t=jt.identifierPrefix;if(ht){var a=qn,n=tn;a=(n&~(1<<32-da(n)-1)).toString(32)+a,t="_"+t+"R_"+a,a=Kt++,0<a&&(t+="H"+a.toString(32)),t+="_"}else a=pa++,t="_"+t+"r_"+a.toString(32)+"_";return e.memoizedState=t},useHostTransitionStatus:Yu,useFormState:Xh,useActionState:Xh,useOptimistic:function(e){var t=qt();t.memoizedState=t.baseState=e;var a={pending:null,lanes:0,dispatch:null,lastRenderedReducer:null,lastRenderedState:null};return t.queue=a,t=Wu.bind(null,Fe,!0,a),a.dispatch=t,[e,t]},useMemoCache:Zo,useCacheRefresh:function(){return qt().memoizedState=Wp.bind(null,Fe)},useEffectEvent:function(e){var t=qt(),a={impl:e};return t.memoizedState=a,function(){if((At&2)!==0)throw Error(c(440));return a.impl.apply(void 0,arguments)}}},Xu={readContext:ma,use:uo,useCallback:ld,useContext:ma,useEffect:Gu,useImperativeHandle:od,useInsertionEffect:td,useLayoutEffect:ad,useMemo:sd,useReducer:fo,useRef:Jh,useState:function(){return fo(qa)},useDebugValue:Vu,useDeferredValue:function(e,t){var a=Gt();return id(a,We.memoizedState,e,t)},useTransition:function(){var e=fo(qa)[0],t=Gt().memoizedState;return[typeof e=="boolean"?e:Xo(e),t]},useSyncExternalStore:ho,useId:fd,useHostTransitionStatus:Yu,useFormState:Zh,useActionState:Zh,useOptimistic:function(e,t){var a=Gt();return Gh(a,We,e,t)},useMemoCache:Zo,useCacheRefresh:hd};Xu.useEffectEvent=ed;var gd={readContext:ma,use:uo,useCallback:ld,useContext:ma,useEffect:Gu,useImperativeHandle:od,useInsertionEffect:td,useLayoutEffect:ad,useMemo:sd,useReducer:gr,useRef:Jh,useState:function(){return gr(qa)},useDebugValue:Vu,useDeferredValue:function(e,t){var a=Gt();return We===null?Ku(a,e,t):id(a,We.memoizedState,e,t)},useTransition:function(){var e=gr(qa)[0],t=Gt().memoizedState;return[typeof e=="boolean"?e:Xo(e),t]},useSyncExternalStore:ho,useId:fd,useHostTransitionStatus:Yu,useFormState:Ih,useActionState:Ih,useOptimistic:function(e,t){var a=Gt();return We!==null?Gh(a,We,e,t):(a.baseState=e,[e,a.queue.dispatch])},useMemoCache:Zo,useCacheRefresh:hd};gd.useEffectEvent=ed;function Zu(e,t,a,n){t=e.memoizedState,a=a(n,t),a=a==null?t:b({},t,a),e.memoizedState=a,e.lanes===0&&(e.updateQueue.baseState=a)}var Qu={enqueueSetState:function(e,t,a){e=e._reactInternals;var n=Cn(),i=D(n);i.payload=t,a!=null&&(i.callback=a),t=H(e,i,n),t!==null&&(fn(t,e,n),Y(t,e,n))},enqueueReplaceState:function(e,t,a){e=e._reactInternals;var n=Cn(),i=D(n);i.tag=1,i.payload=t,a!=null&&(i.callback=a),t=H(e,i,n),t!==null&&(fn(t,e,n),Y(t,e,n))},enqueueForceUpdate:function(e,t){e=e._reactInternals;var a=Cn(),n=D(a);n.tag=2,t!=null&&(n.callback=t),t=H(e,n,a),t!==null&&(fn(t,e,a),Y(t,e,a))}};function yd(e,t,a,n,i,u,p){return e=e.stateNode,typeof e.shouldComponentUpdate=="function"?e.shouldComponentUpdate(n,u,p):t.prototype&&t.prototype.isPureReactComponent?!Tl(a,n)||!Tl(i,u):!0}function xd(e,t,a,n){e=t.state,typeof t.componentWillReceiveProps=="function"&&t.componentWillReceiveProps(a,n),typeof t.UNSAFE_componentWillReceiveProps=="function"&&t.UNSAFE_componentWillReceiveProps(a,n),t.state!==e&&Qu.enqueueReplaceState(t,t.state,null)}function _i(e,t){var a=t;if("ref"in t){a={};for(var n in t)n!=="ref"&&(a[n]=t[n])}if(e=e.defaultProps){a===t&&(a=b({},a));for(var i in e)a[i]===void 0&&(a[i]=e[i])}return a}function wd(e){fi(e)}function bd(e){console.error(e)}function Md(e){fi(e)}function g0(e,t){try{var a=e.onUncaughtError;a(t.value,{componentStack:t.stack})}catch(n){setTimeout(function(){throw n})}}function Sd(e,t,a){try{var n=e.onCaughtError;n(a.value,{componentStack:a.stack,errorBoundary:t.tag===1?t.stateNode:null})}catch(i){setTimeout(function(){throw i})}}function Iu(e,t,a){return a=D(a),a.tag=3,a.payload={element:null},a.callback=function(){g0(e,t)},a}function Td(e){return e=D(e),e.tag=3,e}function Cd(e,t,a,n){var i=a.type.getDerivedStateFromError;if(typeof i=="function"){var u=n.value;e.payload=function(){return i(u)},e.callback=function(){Sd(t,a,n)}}var p=a.stateNode;p!==null&&typeof p.componentDidCatch=="function"&&(e.callback=function(){Sd(t,a,n),typeof i!="function"&&(zs===null?zs=new Set([this]):zs.add(this));var w=n.stack;this.componentDidCatch(n.value,{componentStack:w!==null?w:""})})}function Zp(e,t,a,n,i){if(a.flags|=32768,n!==null&&typeof n=="object"&&typeof n.then=="function"){if(t=a.alternate,t!==null&&Kn(t,a,i,!0),a=Le.current,a!==null){switch(a.tag){case 31:case 13:return je===null?E0():a.alternate===null&&aa===0&&(aa=3),a.flags&=-257,a.flags|=65536,a.lanes=i,n===Ha?a.flags|=16384:(t=a.updateQueue,t===null?a.updateQueue=new Set([n]):t.add(n),Sf(e,n,i)),!1;case 22:return a.flags|=65536,n===Ha?a.flags|=16384:(t=a.updateQueue,t===null?(t={transitions:null,markerInstances:null,retryQueue:new Set([n])},a.updateQueue=t):(a=t.retryQueue,a===null?t.retryQueue=new Set([n]):a.add(n)),Sf(e,n,i)),!1}throw Error(c(435,a.tag))}return Sf(e,n,i),E0(),!1}if(ht)return t=Le.current,t!==null?((t.flags&65536)===0&&(t.flags|=256),t.flags|=65536,t.lanes=i,n!==hc&&(e=Error(c(422),{cause:n}),Rl(Ia(e,a)))):(n!==hc&&(t=Error(c(423),{cause:n}),Rl(Ia(t,a))),e=e.current.alternate,e.flags|=65536,i&=-i,e.lanes|=i,n=Ia(n,a),i=Iu(e.stateNode,n,i),te(e,i),aa!==4&&(aa=2)),!1;var u=Error(c(520),{cause:n});if(u=Ia(u,a),zc===null?zc=[u]:zc.push(u),aa!==4&&(aa=2),t===null)return!0;n=Ia(n,a),a=t;do{switch(a.tag){case 3:return a.flags|=65536,e=i&-i,a.lanes|=e,e=Iu(a.stateNode,n,e),te(a,e),!1;case 1:if(t=a.type,u=a.stateNode,(a.flags&128)===0&&(typeof t.getDerivedStateFromError=="function"||u!==null&&typeof u.componentDidCatch=="function"&&(zs===null||!zs.has(u))))return a.flags|=65536,i&=-i,a.lanes|=i,i=Td(i),Cd(i,e,a,n),te(a,i),!1}a=a.return}while(a!==null);return!1}var Ju=Error(c(461)),ua=!1;function _a(e,t,a,n){t.child=e===null?M(t,null,a,n):y(t,e.child,a,n)}function _d(e,t,a,n,i){a=a.render;var u=t.ref;if("ref"in n){var p={};for(var w in n)w!=="ref"&&(p[w]=n[w])}else p=n;return on(t),n=Ca(e,t,a,p,u,i),w=Pn(),e!==null&&!ua?(Wo(e,t,i),Hl(e,t,i)):(ht&&w&&yi(t),t.flags|=1,_a(e,t,n,i),t.child)}function zd(e,t,a,n,i){if(e===null){var u=a.type;return typeof u=="function"&&!gs(u)&&u.defaultProps===void 0&&a.compare===null?(t.tag=15,t.type=u,Ad(e,t,u,n,i)):(e=El(a.type,null,n,t,t.mode,i),e.ref=t.ref,e.return=t,t.child=e)}if(u=e.child,!sf(e,i)){var p=u.memoizedProps;if(a=a.compare,a=a!==null?a:Tl,a(p,n)&&e.ref===t.ref)return Hl(e,t,i)}return t.flags|=1,e=Ln(u,n),e.ref=t.ref,e.return=t,t.child=e}function Ad(e,t,a,n,i){if(e!==null){var u=e.memoizedProps;if(Tl(u,n)&&e.ref===t.ref)if(ua=!1,t.pendingProps=n=u,sf(e,i))(e.flags&131072)!==0&&(ua=!0);else return t.lanes=e.lanes,Hl(e,t,i)}return $u(e,t,a,n,i)}function Ed(e,t,a,n){var i=n.children,u=e!==null?e.memoizedState:null;if(e===null&&t.stateNode===null&&(t.stateNode={_visibility:1,_pendingMarkers:null,_retryCache:null,_transitions:null}),n.mode==="hidden"){if((t.flags&128)!==0){if(u=u!==null?u.baseLanes|a:a,e!==null){for(n=t.child=e.child,i=0;n!==null;)i=i|n.lanes|n.childLanes,n=n.sibling;n=i&~u}else n=0,t.child=null;return Rd(e,t,u,a,n)}if((a&536870912)!==0)t.memoizedState={baseLanes:0,cachePool:null},e!==null&&Po(t,u!==null?u.cachePool:null),u!==null?He(t,u):qe(),Ye(t);else return n=t.lanes=536870912,Rd(e,t,u!==null?u.baseLanes|a:a,a,n)}else u!==null?(Po(t,u.cachePool),He(t,u),Ne(),t.memoizedState=null):(e!==null&&Po(t,null),qe(),Ne());return _a(e,t,i,a),t.child}function wc(e,t){return e!==null&&e.tag===22||t.stateNode!==null||(t.stateNode={_visibility:1,_pendingMarkers:null,_retryCache:null,_transitions:null}),t.sibling}function Rd(e,t,a,n,i){var u=dr();return u=u===null?null:{parent:Wt._currentValue,pool:u},t.memoizedState={baseLanes:a,cachePool:u},e!==null&&Po(t,null),qe(),Ye(t),e!==null&&Kn(e,t,n,!0),t.childLanes=i,null}function y0(e,t){return t=w0({mode:t.mode,children:t.children},e.mode),t.ref=e.ref,e.child=t,t.return=e,t}function Nd(e,t,a){return y(t,e.child,null,a),e=y0(t,t.pendingProps),e.flags|=2,ze(t),t.memoizedState=null,e}function Qp(e,t,a){var n=t.pendingProps,i=(t.flags&128)!==0;if(t.flags&=-129,e===null){if(ht){if(n.mode==="hidden")return e=y0(t,n),t.lanes=536870912,wc(null,e);if(Ge(t),(e=kt)?(e=Vm(e,an),e=e!==null&&e.data==="&"?e:null,e!==null&&(t.memoizedState={dehydrated:e,treeContext:Fn!==null?{id:tn,overflow:qn}:null,retryLane:536870912,hydrationErrors:null},a=vi(e),a.return=t,t.child=a,ca=t,kt=null)):e=null,e===null)throw ro(t);return t.lanes=536870912,null}return y0(t,n)}var u=e.memoizedState;if(u!==null){var p=u.dehydrated;if(Ge(t),i)if(t.flags&256)t.flags&=-257,t=Nd(e,t,a);else if(t.memoizedState!==null)t.child=e.child,t.flags|=128,t=null;else throw Error(c(558));else if(ua||Kn(e,t,a,!1),i=(a&e.childLanes)!==0,ua||i){if(n=jt,n!==null&&(p=Rn(n,a),p!==0&&p!==u.retryLane))throw u.retryLane=p,lo(e,p),fn(n,e,p),Ju;E0(),t=Nd(e,t,a)}else e=u.treeContext,kt=Yn(p.nextSibling),ca=t,ht=!0,Ho=null,an=!1,e!==null&&fc(t,e),t=y0(t,n),t.flags|=4096;return t}return e=Ln(e.child,{mode:n.mode,children:n.children}),e.ref=t.ref,t.child=e,e.return=t,e}function x0(e,t){var a=t.ref;if(a===null)e!==null&&e.ref!==null&&(t.flags|=4194816);else{if(typeof a!="function"&&typeof a!="object")throw Error(c(284));(e===null||e.ref!==a)&&(t.flags|=4194816)}}function $u(e,t,a,n,i){return on(t),a=Ca(e,t,a,n,void 0,i),n=Pn(),e!==null&&!ua?(Wo(e,t,i),Hl(e,t,i)):(ht&&n&&yi(t),t.flags|=1,_a(e,t,a,i),t.child)}function Dd(e,t,a,n,i,u){return on(t),t.updateQueue=null,a=ln(t,n,a,i),ja(e),n=Pn(),e!==null&&!ua?(Wo(e,t,u),Hl(e,t,u)):(ht&&n&&yi(t),t.flags|=1,_a(e,t,a,u),t.child)}function kd(e,t,a,n,i){if(on(t),t.stateNode===null){var u=wn,p=a.contextType;typeof p=="object"&&p!==null&&(u=ma(p)),u=new a(n,u),t.memoizedState=u.state!==null&&u.state!==void 0?u.state:null,u.updater=Qu,t.stateNode=u,u._reactInternals=t,u=t.stateNode,u.props=n,u.state=t.memoizedState,u.refs={},O(t),p=a.contextType,u.context=typeof p=="object"&&p!==null?ma(p):wn,u.state=t.memoizedState,p=a.getDerivedStateFromProps,typeof p=="function"&&(Zu(t,a,p,n),u.state=t.memoizedState),typeof a.getDerivedStateFromProps=="function"||typeof u.getSnapshotBeforeUpdate=="function"||typeof u.UNSAFE_componentWillMount!="function"&&typeof u.componentWillMount!="function"||(p=u.state,typeof u.componentWillMount=="function"&&u.componentWillMount(),typeof u.UNSAFE_componentWillMount=="function"&&u.UNSAFE_componentWillMount(),p!==u.state&&Qu.enqueueReplaceState(u,u.state,null),xe(t,n,u,i),fe(),u.state=t.memoizedState),typeof u.componentDidMount=="function"&&(t.flags|=4194308),n=!0}else if(e===null){u=t.stateNode;var w=t.memoizedProps,V=_i(a,w);u.props=V;var ce=u.context,Te=a.contextType;p=wn,typeof Te=="object"&&Te!==null&&(p=ma(Te));var Re=a.getDerivedStateFromProps;Te=typeof Re=="function"||typeof u.getSnapshotBeforeUpdate=="function",w=t.pendingProps!==w,Te||typeof u.UNSAFE_componentWillReceiveProps!="function"&&typeof u.componentWillReceiveProps!="function"||(w||ce!==p)&&xd(t,u,n,p),z=!1;var de=t.memoizedState;u.state=de,xe(t,n,u,i),fe(),ce=t.memoizedState,w||de!==ce||z?(typeof Re=="function"&&(Zu(t,a,Re,n),ce=t.memoizedState),(V=z||yd(t,a,V,n,de,ce,p))?(Te||typeof u.UNSAFE_componentWillMount!="function"&&typeof u.componentWillMount!="function"||(typeof u.componentWillMount=="function"&&u.componentWillMount(),typeof u.UNSAFE_componentWillMount=="function"&&u.UNSAFE_componentWillMount()),typeof u.componentDidMount=="function"&&(t.flags|=4194308)):(typeof u.componentDidMount=="function"&&(t.flags|=4194308),t.memoizedProps=n,t.memoizedState=ce),u.props=n,u.state=ce,u.context=p,n=V):(typeof u.componentDidMount=="function"&&(t.flags|=4194308),n=!1)}else{u=t.stateNode,q(e,t),p=t.memoizedProps,Te=_i(a,p),u.props=Te,Re=t.pendingProps,de=u.context,ce=a.contextType,V=wn,typeof ce=="object"&&ce!==null&&(V=ma(ce)),w=a.getDerivedStateFromProps,(ce=typeof w=="function"||typeof u.getSnapshotBeforeUpdate=="function")||typeof u.UNSAFE_componentWillReceiveProps!="function"&&typeof u.componentWillReceiveProps!="function"||(p!==Re||de!==V)&&xd(t,u,n,V),z=!1,de=t.memoizedState,u.state=de,xe(t,n,u,i),fe();var ge=t.memoizedState;p!==Re||de!==ge||z||e!==null&&e.dependencies!==null&&jo(e.dependencies)?(typeof w=="function"&&(Zu(t,a,w,n),ge=t.memoizedState),(Te=z||yd(t,a,Te,n,de,ge,V)||e!==null&&e.dependencies!==null&&jo(e.dependencies))?(ce||typeof u.UNSAFE_componentWillUpdate!="function"&&typeof u.componentWillUpdate!="function"||(typeof u.componentWillUpdate=="function"&&u.componentWillUpdate(n,ge,V),typeof u.UNSAFE_componentWillUpdate=="function"&&u.UNSAFE_componentWillUpdate(n,ge,V)),typeof u.componentDidUpdate=="function"&&(t.flags|=4),typeof u.getSnapshotBeforeUpdate=="function"&&(t.flags|=1024)):(typeof u.componentDidUpdate!="function"||p===e.memoizedProps&&de===e.memoizedState||(t.flags|=4),typeof u.getSnapshotBeforeUpdate!="function"||p===e.memoizedProps&&de===e.memoizedState||(t.flags|=1024),t.memoizedProps=n,t.memoizedState=ge),u.props=n,u.state=ge,u.context=V,n=Te):(typeof u.componentDidUpdate!="function"||p===e.memoizedProps&&de===e.memoizedState||(t.flags|=4),typeof u.getSnapshotBeforeUpdate!="function"||p===e.memoizedProps&&de===e.memoizedState||(t.flags|=1024),n=!1)}return u=n,x0(e,t),n=(t.flags&128)!==0,u||n?(u=t.stateNode,a=n&&typeof a.getDerivedStateFromError!="function"?null:u.render(),t.flags|=1,e!==null&&n?(t.child=y(t,e.child,null,i),t.child=y(t,null,a,i)):_a(e,t,a,i),t.memoizedState=u.state,e=t.child):e=Hl(e,t,i),e}function Ud(e,t,a,n){return Lo(),t.flags|=256,_a(e,t,a,n),t.child}var ef={dehydrated:null,treeContext:null,retryLane:0,hydrationErrors:null};function tf(e){return{baseLanes:e,cachePool:pc()}}function af(e,t,a){return e=e!==null?e.childLanes&~a:0,t&&(e|=Tn),e}function Od(e,t,a){var n=t.pendingProps,i=!1,u=(t.flags&128)!==0,p;if((p=u)||(p=e!==null&&e.memoizedState===null?!1:(Se.current&2)!==0),p&&(i=!0,t.flags&=-129),p=(t.flags&32)!==0,t.flags&=-33,e===null){if(ht){if(i?Ue(t):Ne(),(e=kt)?(e=Vm(e,an),e=e!==null&&e.data!=="&"?e:null,e!==null&&(t.memoizedState={dehydrated:e,treeContext:Fn!==null?{id:tn,overflow:qn}:null,retryLane:536870912,hydrationErrors:null},a=vi(e),a.return=t,t.child=a,ca=t,kt=null)):e=null,e===null)throw ro(t);return jf(e)?t.lanes=32:t.lanes=536870912,null}var w=n.children;return n=n.fallback,i?(Ne(),i=t.mode,w=w0({mode:"hidden",children:w},i),n=so(n,i,a,null),w.return=t,n.return=t,w.sibling=n,t.child=w,n=t.child,n.memoizedState=tf(a),n.childLanes=af(e,p,a),t.memoizedState=ef,wc(null,n)):(Ue(t),nf(t,w))}var V=e.memoizedState;if(V!==null&&(w=V.dehydrated,w!==null)){if(u)t.flags&256?(Ue(t),t.flags&=-257,t=of(e,t,a)):t.memoizedState!==null?(Ne(),t.child=e.child,t.flags|=128,t=null):(Ne(),w=n.fallback,i=t.mode,n=w0({mode:"visible",children:n.children},i),w=so(w,i,a,null),w.flags|=2,n.return=t,w.return=t,n.sibling=w,t.child=n,y(t,e.child,null,a),n=t.child,n.memoizedState=tf(a),n.childLanes=af(e,p,a),t.memoizedState=ef,t=wc(null,n));else if(Ue(t),jf(w)){if(p=w.nextSibling&&w.nextSibling.dataset,p)var ce=p.dgst;p=ce,n=Error(c(419)),n.stack="",n.digest=p,Rl({value:n,source:null,stack:null}),t=of(e,t,a)}else if(ua||Kn(e,t,a,!1),p=(a&e.childLanes)!==0,ua||p){if(p=jt,p!==null&&(n=Rn(p,a),n!==0&&n!==V.retryLane))throw V.retryLane=n,lo(e,n),fn(p,e,n),Ju;Lf(w)||E0(),t=of(e,t,a)}else Lf(w)?(t.flags|=192,t.child=e.child,t=null):(e=V.treeContext,kt=Yn(w.nextSibling),ca=t,ht=!0,Ho=null,an=!1,e!==null&&fc(t,e),t=nf(t,n.children),t.flags|=4096);return t}return i?(Ne(),w=n.fallback,i=t.mode,V=e.child,ce=V.sibling,n=Ln(V,{mode:"hidden",children:n.children}),n.subtreeFlags=V.subtreeFlags&65011712,ce!==null?w=Ln(ce,w):(w=so(w,i,a,null),w.flags|=2),w.return=t,n.return=t,n.sibling=w,t.child=n,wc(null,n),n=t.child,w=e.child.memoizedState,w===null?w=tf(a):(i=w.cachePool,i!==null?(V=Wt._currentValue,i=i.parent!==V?{parent:V,pool:V}:i):i=pc(),w={baseLanes:w.baseLanes|a,cachePool:i}),n.memoizedState=w,n.childLanes=af(e,p,a),t.memoizedState=ef,wc(e.child,n)):(Ue(t),a=e.child,e=a.sibling,a=Ln(a,{mode:"visible",children:n.children}),a.return=t,a.sibling=null,e!==null&&(p=t.deletions,p===null?(t.deletions=[e],t.flags|=16):p.push(e)),t.child=a,t.memoizedState=null,a)}function nf(e,t){return t=w0({mode:"visible",children:t},e.mode),t.return=e,e.child=t}function w0(e,t){return e=Sa(22,e,null,t),e.lanes=0,e}function of(e,t,a){return y(t,e.child,null,a),e=nf(t,t.pendingProps.children),e.flags|=2,t.memoizedState=null,e}function Bd(e,t,a){e.lanes|=t;var n=e.alternate;n!==null&&(n.lanes|=t),wi(e.return,t,a)}function lf(e,t,a,n,i,u){var p=e.memoizedState;p===null?e.memoizedState={isBackwards:t,rendering:null,renderingStartTime:0,last:n,tail:a,tailMode:i,treeForkCount:u}:(p.isBackwards=t,p.rendering=null,p.renderingStartTime=0,p.last=n,p.tail=a,p.tailMode=i,p.treeForkCount=u)}function Hd(e,t,a){var n=t.pendingProps,i=n.revealOrder,u=n.tail;n=n.children;var p=Se.current,w=(p&2)!==0;if(w?(p=p&1|2,t.flags|=128):p&=1,me(Se,p),_a(e,t,n,a),n=ht?gi:0,!w&&e!==null&&(e.flags&128)!==0)e:for(e=t.child;e!==null;){if(e.tag===13)e.memoizedState!==null&&Bd(e,a,t);else if(e.tag===19)Bd(e,a,t);else if(e.child!==null){e.child.return=e,e=e.child;continue}if(e===t)break e;for(;e.sibling===null;){if(e.return===null||e.return===t)break e;e=e.return}e.sibling.return=e.return,e=e.sibling}switch(i){case"forwards":for(a=t.child,i=null;a!==null;)e=a.alternate,e!==null&&Be(e)===null&&(i=a),a=a.sibling;a=i,a===null?(i=t.child,t.child=null):(i=a.sibling,a.sibling=null),lf(t,!1,i,a,u,n);break;case"backwards":case"unstable_legacy-backwards":for(a=null,i=t.child,t.child=null;i!==null;){if(e=i.alternate,e!==null&&Be(e)===null){t.child=i;break}e=i.sibling,i.sibling=a,a=i,i=e}lf(t,!0,a,null,u,n);break;case"together":lf(t,!1,null,null,void 0,n);break;default:t.memoizedState=null}return t.child}function Hl(e,t,a){if(e!==null&&(t.dependencies=e.dependencies),_s|=t.lanes,(a&t.childLanes)===0)if(e!==null){if(Kn(e,t,a,!1),(a&t.childLanes)===0)return null}else return null;if(e!==null&&t.child!==e.child)throw Error(c(153));if(t.child!==null){for(e=t.child,a=Ln(e,e.pendingProps),t.child=a,a.return=t;e.sibling!==null;)e=e.sibling,a=a.sibling=Ln(e,e.pendingProps),a.return=t;a.sibling=null}return t.child}function sf(e,t){return(e.lanes&t)!==0?!0:(e=e.dependencies,!!(e!==null&&jo(e)))}function Ip(e,t,a){switch(t.tag){case 3:ke(t,t.stateNode.containerInfo),Vn(t,Wt,e.memoizedState.cache),Lo();break;case 27:case 5:Ke(t);break;case 4:ke(t,t.stateNode.containerInfo);break;case 10:Vn(t,t.type,t.memoizedProps.value);break;case 31:if(t.memoizedState!==null)return t.flags|=128,Ge(t),null;break;case 13:var n=t.memoizedState;if(n!==null)return n.dehydrated!==null?(Ue(t),t.flags|=128,null):(a&t.child.childLanes)!==0?Od(e,t,a):(Ue(t),e=Hl(e,t,a),e!==null?e.sibling:null);Ue(t);break;case 19:var i=(e.flags&128)!==0;if(n=(a&t.childLanes)!==0,n||(Kn(e,t,a,!1),n=(a&t.childLanes)!==0),i){if(n)return Hd(e,t,a);t.flags|=128}if(i=t.memoizedState,i!==null&&(i.rendering=null,i.tail=null,i.lastEffect=null),me(Se,Se.current),n)break;return null;case 22:return t.lanes=0,Ed(e,t,a,t.pendingProps);case 24:Vn(t,Wt,e.memoizedState.cache)}return Hl(e,t,a)}function Ld(e,t,a){if(e!==null)if(e.memoizedProps!==t.pendingProps)ua=!0;else{if(!sf(e,a)&&(t.flags&128)===0)return ua=!1,Ip(e,t,a);ua=(e.flags&131072)!==0}else ua=!1,ht&&(t.flags&1048576)!==0&&ir(t,gi,t.index);switch(t.lanes=0,t.tag){case 16:e:{var n=t.pendingProps;if(e=Yo(t.elementType),t.type=e,typeof e=="function")gs(e)?(n=_i(e,n),t.tag=1,t=kd(null,t,e,n,a)):(t.tag=0,t=$u(null,t,e,n,a));else{if(e!=null){var i=e.$$typeof;if(i===_){t.tag=11,t=_d(null,t,e,n,a);break e}else if(i===le){t.tag=14,t=zd(null,t,e,n,a);break e}}throw t=se(e)||e,Error(c(306,t,""))}}return t;case 0:return $u(e,t,t.type,t.pendingProps,a);case 1:return n=t.type,i=_i(n,t.pendingProps),kd(e,t,n,i,a);case 3:e:{if(ke(t,t.stateNode.containerInfo),e===null)throw Error(c(387));n=t.pendingProps;var u=t.memoizedState;i=u.element,q(e,t),xe(t,n,null,a);var p=t.memoizedState;if(n=p.cache,Vn(t,Wt,n),n!==u.cache&&ur(t,[Wt],a,!0),fe(),n=p.element,u.isDehydrated)if(u={element:n,isDehydrated:!1,cache:p.cache},t.updateQueue.baseState=u,t.memoizedState=u,t.flags&256){t=Ud(e,t,n,a);break e}else if(n!==i){i=Ia(Error(c(424)),t),Rl(i),t=Ud(e,t,n,a);break e}else{switch(e=t.stateNode.containerInfo,e.nodeType){case 9:e=e.body;break;default:e=e.nodeName==="HTML"?e.ownerDocument.body:e}for(kt=Yn(e.firstChild),ca=t,ht=!0,Ho=null,an=!0,a=M(t,null,n,a),t.child=a;a;)a.flags=a.flags&-3|4096,a=a.sibling}else{if(Lo(),n===i){t=Hl(e,t,a);break e}_a(e,t,n,a)}t=t.child}return t;case 26:return x0(e,t),e===null?(a=Zm(t.type,null,t.pendingProps,null))?t.memoizedState=a:ht||(a=t.type,e=t.pendingProps,n=B0(ve.current).createElement(a),n[la]=t,n[ga]=e,za(n,a,e),ta(n),t.stateNode=n):t.memoizedState=Zm(t.type,e.memoizedProps,t.pendingProps,e.memoizedState),null;case 27:return Ke(t),e===null&&ht&&(n=t.stateNode=Ym(t.type,t.pendingProps,ve.current),ca=t,an=!0,i=kt,Ns(t.type)?(Ff=i,kt=Yn(n.firstChild)):kt=i),_a(e,t,t.pendingProps.children,a),x0(e,t),e===null&&(t.flags|=4194304),t.child;case 5:return e===null&&ht&&((i=n=kt)&&(n=zv(n,t.type,t.pendingProps,an),n!==null?(t.stateNode=n,ca=t,kt=Yn(n.firstChild),an=!1,i=!0):i=!1),i||ro(t)),Ke(t),i=t.type,u=t.pendingProps,p=e!==null?e.memoizedProps:null,n=u.children,Of(i,u)?n=null:p!==null&&Of(i,p)&&(t.flags|=32),t.memoizedState!==null&&(i=Ca(e,t,Bl,null,null,a),Oc._currentValue=i),x0(e,t),_a(e,t,n,a),t.child;case 6:return e===null&&ht&&((e=a=kt)&&(a=Av(a,t.pendingProps,an),a!==null?(t.stateNode=a,ca=t,kt=null,e=!0):e=!1),e||ro(t)),null;case 13:return Od(e,t,a);case 4:return ke(t,t.stateNode.containerInfo),n=t.pendingProps,e===null?t.child=y(t,null,n,a):_a(e,t,n,a),t.child;case 11:return _d(e,t,t.type,t.pendingProps,a);case 7:return _a(e,t,t.pendingProps,a),t.child;case 8:return _a(e,t,t.pendingProps.children,a),t.child;case 12:return _a(e,t,t.pendingProps.children,a),t.child;case 10:return n=t.pendingProps,Vn(t,t.type,n.value),_a(e,t,n.children,a),t.child;case 9:return i=t.type._context,n=t.pendingProps.children,on(t),i=ma(i),n=n(i),t.flags|=1,_a(e,t,n,a),t.child;case 14:return zd(e,t,t.type,t.pendingProps,a);case 15:return Ad(e,t,t.type,t.pendingProps,a);case 19:return Hd(e,t,a);case 31:return Qp(e,t,a);case 22:return Ed(e,t,a,t.pendingProps);case 24:return on(t),n=ma(Wt),e===null?(i=dr(),i===null&&(i=jt,u=fr(),i.pooledCache=u,u.refCount++,u!==null&&(i.pooledCacheLanes|=a),i=u),t.memoizedState={parent:n,cache:i},O(t),Vn(t,Wt,i)):((e.lanes&a)!==0&&(q(e,t),xe(t,null,null,a),fe()),i=e.memoizedState,u=t.memoizedState,i.parent!==n?(i={parent:n,cache:n},t.memoizedState=i,t.lanes===0&&(t.memoizedState=t.updateQueue.baseState=i),Vn(t,Wt,n)):(n=u.cache,Vn(t,Wt,n),n!==i.cache&&ur(t,[Wt],a,!0))),_a(e,t,t.pendingProps.children,a),t.child;case 29:throw t.pendingProps}throw Error(c(156,t.tag))}function Ll(e){e.flags|=4}function rf(e,t,a,n,i){if((t=(e.mode&32)!==0)&&(t=!1),t){if(e.flags|=16777216,(i&335544128)===i)if(e.stateNode.complete)e.flags|=8192;else if(fm())e.flags|=8192;else throw ya=Ha,vc}else e.flags&=-16777217}function jd(e,t){if(t.type!=="stylesheet"||(t.state.loading&4)!==0)e.flags&=-16777217;else if(e.flags|=16777216,!e1(t))if(fm())e.flags|=8192;else throw ya=Ha,vc}function b0(e,t){t!==null&&(e.flags|=4),e.flags&16384&&(t=e.tag!==22?Zc():536870912,e.lanes|=t,Tr|=t)}function bc(e,t){if(!ht)switch(e.tailMode){case"hidden":t=e.tail;for(var a=null;t!==null;)t.alternate!==null&&(a=t),t=t.sibling;a===null?e.tail=null:a.sibling=null;break;case"collapsed":a=e.tail;for(var n=null;a!==null;)a.alternate!==null&&(n=a),a=a.sibling;n===null?t||e.tail===null?e.tail=null:e.tail.sibling=null:n.sibling=null}}function Pt(e){var t=e.alternate!==null&&e.alternate.child===e.child,a=0,n=0;if(t)for(var i=e.child;i!==null;)a|=i.lanes|i.childLanes,n|=i.subtreeFlags&65011712,n|=i.flags&65011712,i.return=e,i=i.sibling;else for(i=e.child;i!==null;)a|=i.lanes|i.childLanes,n|=i.subtreeFlags,n|=i.flags,i.return=e,i=i.sibling;return e.subtreeFlags|=n,e.childLanes=a,t}function Jp(e,t,a){var n=t.pendingProps;switch(rr(t),t.tag){case 16:case 15:case 0:case 11:case 7:case 8:case 12:case 9:case 14:return Pt(t),null;case 1:return Pt(t),null;case 3:return a=t.stateNode,n=null,e!==null&&(n=e.memoizedState.cache),t.memoizedState.cache!==n&&(t.flags|=2048),nn(Wt),ue(),a.pendingContext&&(a.context=a.pendingContext,a.pendingContext=null),(e===null||e.child===null)&&(yt(t)?Ll(t):e===null||e.memoizedState.isDehydrated&&(t.flags&256)===0||(t.flags|=1024,ws())),Pt(t),null;case 26:var i=t.type,u=t.memoizedState;return e===null?(Ll(t),u!==null?(Pt(t),jd(t,u)):(Pt(t),rf(t,i,null,n,a))):u?u!==e.memoizedState?(Ll(t),Pt(t),jd(t,u)):(Pt(t),t.flags&=-16777217):(e=e.memoizedProps,e!==n&&Ll(t),Pt(t),rf(t,i,e,n,a)),null;case 27:if(I(t),a=ve.current,i=t.type,e!==null&&t.stateNode!=null)e.memoizedProps!==n&&Ll(t);else{if(!n){if(t.stateNode===null)throw Error(c(166));return Pt(t),null}e=F.current,yt(t)?cr(t):(e=Ym(i,n,a),t.stateNode=e,Ll(t))}return Pt(t),null;case 5:if(I(t),i=t.type,e!==null&&t.stateNode!=null)e.memoizedProps!==n&&Ll(t);else{if(!n){if(t.stateNode===null)throw Error(c(166));return Pt(t),null}if(u=F.current,yt(t))cr(t);else{var p=B0(ve.current);switch(u){case 1:u=p.createElementNS("http://www.w3.org/2000/svg",i);break;case 2:u=p.createElementNS("http://www.w3.org/1998/Math/MathML",i);break;default:switch(i){case"svg":u=p.createElementNS("http://www.w3.org/2000/svg",i);break;case"math":u=p.createElementNS("http://www.w3.org/1998/Math/MathML",i);break;case"script":u=p.createElement("div"),u.innerHTML="<script><\/script>",u=u.removeChild(u.firstChild);break;case"select":u=typeof n.is=="string"?p.createElement("select",{is:n.is}):p.createElement("select"),n.multiple?u.multiple=!0:n.size&&(u.size=n.size);break;default:u=typeof n.is=="string"?p.createElement(i,{is:n.is}):p.createElement(i)}}u[la]=t,u[ga]=n;e:for(p=t.child;p!==null;){if(p.tag===5||p.tag===6)u.appendChild(p.stateNode);else if(p.tag!==4&&p.tag!==27&&p.child!==null){p.child.return=p,p=p.child;continue}if(p===t)break e;for(;p.sibling===null;){if(p.return===null||p.return===t)break e;p=p.return}p.sibling.return=p.return,p=p.sibling}t.stateNode=u;e:switch(za(u,i,n),i){case"button":case"input":case"select":case"textarea":n=!!n.autoFocus;break e;case"img":n=!0;break e;default:n=!1}n&&Ll(t)}}return Pt(t),rf(t,t.type,e===null?null:e.memoizedProps,t.pendingProps,a),null;case 6:if(e&&t.stateNode!=null)e.memoizedProps!==n&&Ll(t);else{if(typeof n!="string"&&t.stateNode===null)throw Error(c(166));if(e=ve.current,yt(t)){if(e=t.stateNode,a=t.memoizedProps,n=null,i=ca,i!==null)switch(i.tag){case 27:case 5:n=i.memoizedProps}e[la]=t,e=!!(e.nodeValue===a||n!==null&&n.suppressHydrationWarning===!0||Om(e.nodeValue,a)),e||ro(t,!0)}else e=B0(e).createTextNode(n),e[la]=t,t.stateNode=e}return Pt(t),null;case 31:if(a=t.memoizedState,e===null||e.memoizedState!==null){if(n=yt(t),a!==null){if(e===null){if(!n)throw Error(c(318));if(e=t.memoizedState,e=e!==null?e.dehydrated:null,!e)throw Error(c(557));e[la]=t}else Lo(),(t.flags&128)===0&&(t.memoizedState=null),t.flags|=4;Pt(t),e=!1}else a=ws(),e!==null&&e.memoizedState!==null&&(e.memoizedState.hydrationErrors=a),e=!0;if(!e)return t.flags&256?(ze(t),t):(ze(t),null);if((t.flags&128)!==0)throw Error(c(558))}return Pt(t),null;case 13:if(n=t.memoizedState,e===null||e.memoizedState!==null&&e.memoizedState.dehydrated!==null){if(i=yt(t),n!==null&&n.dehydrated!==null){if(e===null){if(!i)throw Error(c(318));if(i=t.memoizedState,i=i!==null?i.dehydrated:null,!i)throw Error(c(317));i[la]=t}else Lo(),(t.flags&128)===0&&(t.memoizedState=null),t.flags|=4;Pt(t),i=!1}else i=ws(),e!==null&&e.memoizedState!==null&&(e.memoizedState.hydrationErrors=i),i=!0;if(!i)return t.flags&256?(ze(t),t):(ze(t),null)}return ze(t),(t.flags&128)!==0?(t.lanes=a,t):(a=n!==null,e=e!==null&&e.memoizedState!==null,a&&(n=t.child,i=null,n.alternate!==null&&n.alternate.memoizedState!==null&&n.alternate.memoizedState.cachePool!==null&&(i=n.alternate.memoizedState.cachePool.pool),u=null,n.memoizedState!==null&&n.memoizedState.cachePool!==null&&(u=n.memoizedState.cachePool.pool),u!==i&&(n.flags|=2048)),a!==e&&a&&(t.child.flags|=8192),b0(t,t.updateQueue),Pt(t),null);case 4:return ue(),e===null&&Rf(t.stateNode.containerInfo),Pt(t),null;case 10:return nn(t.type),Pt(t),null;case 19:if(Q(Se),n=t.memoizedState,n===null)return Pt(t),null;if(i=(t.flags&128)!==0,u=n.rendering,u===null)if(i)bc(n,!1);else{if(aa!==0||e!==null&&(e.flags&128)!==0)for(e=t.child;e!==null;){if(u=Be(e),u!==null){for(t.flags|=128,bc(n,!1),e=u.updateQueue,t.updateQueue=e,b0(t,e),t.subtreeFlags=0,e=a,a=t.child;a!==null;)mi(a,e),a=a.sibling;return me(Se,Se.current&1|2),ht&&bn(t,n.treeForkCount),t.child}e=e.sibling}n.tail!==null&&Et()>_0&&(t.flags|=128,i=!0,bc(n,!1),t.lanes=4194304)}else{if(!i)if(e=Be(u),e!==null){if(t.flags|=128,i=!0,e=e.updateQueue,t.updateQueue=e,b0(t,e),bc(n,!0),n.tail===null&&n.tailMode==="hidden"&&!u.alternate&&!ht)return Pt(t),null}else 2*Et()-n.renderingStartTime>_0&&a!==536870912&&(t.flags|=128,i=!0,bc(n,!1),t.lanes=4194304);n.isBackwards?(u.sibling=t.child,t.child=u):(e=n.last,e!==null?e.sibling=u:t.child=u,n.last=u)}return n.tail!==null?(e=n.tail,n.rendering=e,n.tail=e.sibling,n.renderingStartTime=Et(),e.sibling=null,a=Se.current,me(Se,i?a&1|2:a&1),ht&&bn(t,n.treeForkCount),e):(Pt(t),null);case 22:case 23:return ze(t),Oe(),n=t.memoizedState!==null,e!==null?e.memoizedState!==null!==n&&(t.flags|=8192):n&&(t.flags|=8192),n?(a&536870912)!==0&&(t.flags&128)===0&&(Pt(t),t.subtreeFlags&6&&(t.flags|=8192)):Pt(t),a=t.updateQueue,a!==null&&b0(t,a.retryQueue),a=null,e!==null&&e.memoizedState!==null&&e.memoizedState.cachePool!==null&&(a=e.memoizedState.cachePool.pool),n=null,t.memoizedState!==null&&t.memoizedState.cachePool!==null&&(n=t.memoizedState.cachePool.pool),n!==a&&(t.flags|=2048),e!==null&&Q(Ko),null;case 24:return a=null,e!==null&&(a=e.memoizedState.cache),t.memoizedState.cache!==a&&(t.flags|=2048),nn(Wt),Pt(t),null;case 25:return null;case 30:return null}throw Error(c(156,t.tag))}function $p(e,t){switch(rr(t),t.tag){case 1:return e=t.flags,e&65536?(t.flags=e&-65537|128,t):null;case 3:return nn(Wt),ue(),e=t.flags,(e&65536)!==0&&(e&128)===0?(t.flags=e&-65537|128,t):null;case 26:case 27:case 5:return I(t),null;case 31:if(t.memoizedState!==null){if(ze(t),t.alternate===null)throw Error(c(340));Lo()}return e=t.flags,e&65536?(t.flags=e&-65537|128,t):null;case 13:if(ze(t),e=t.memoizedState,e!==null&&e.dehydrated!==null){if(t.alternate===null)throw Error(c(340));Lo()}return e=t.flags,e&65536?(t.flags=e&-65537|128,t):null;case 19:return Q(Se),null;case 4:return ue(),null;case 10:return nn(t.type),null;case 22:case 23:return ze(t),Oe(),e!==null&&Q(Ko),e=t.flags,e&65536?(t.flags=e&-65537|128,t):null;case 24:return nn(Wt),null;case 25:return null;default:return null}}function Fd(e,t){switch(rr(t),t.tag){case 3:nn(Wt),ue();break;case 26:case 27:case 5:I(t);break;case 4:ue();break;case 31:t.memoizedState!==null&&ze(t);break;case 13:ze(t);break;case 19:Q(Se);break;case 10:nn(t.type);break;case 22:case 23:ze(t),Oe(),e!==null&&Q(Ko);break;case 24:nn(Wt)}}function Mc(e,t){try{var a=t.updateQueue,n=a!==null?a.lastEffect:null;if(n!==null){var i=n.next;a=i;do{if((a.tag&e)===e){n=void 0;var u=a.create,p=a.inst;n=u(),p.destroy=n}a=a.next}while(a!==i)}}catch(w){Nt(t,t.return,w)}}function Ts(e,t,a){try{var n=t.updateQueue,i=n!==null?n.lastEffect:null;if(i!==null){var u=i.next;n=u;do{if((n.tag&e)===e){var p=n.inst,w=p.destroy;if(w!==void 0){p.destroy=void 0,i=t;var V=a,ce=w;try{ce()}catch(Te){Nt(i,V,Te)}}}n=n.next}while(n!==u)}}catch(Te){Nt(t,t.return,Te)}}function qd(e){var t=e.updateQueue;if(t!==null){var a=e.stateNode;try{we(t,a)}catch(n){Nt(e,e.return,n)}}}function Gd(e,t,a){a.props=_i(e.type,e.memoizedProps),a.state=e.memoizedState;try{a.componentWillUnmount()}catch(n){Nt(e,t,n)}}function Sc(e,t){try{var a=e.ref;if(a!==null){switch(e.tag){case 26:case 27:case 5:var n=e.stateNode;break;case 30:n=e.stateNode;break;default:n=e.stateNode}typeof a=="function"?e.refCleanup=a(n):a.current=n}}catch(i){Nt(e,t,i)}}function Qo(e,t){var a=e.ref,n=e.refCleanup;if(a!==null)if(typeof n=="function")try{n()}catch(i){Nt(e,t,i)}finally{e.refCleanup=null,e=e.alternate,e!=null&&(e.refCleanup=null)}else if(typeof a=="function")try{a(null)}catch(i){Nt(e,t,i)}else a.current=null}function Vd(e){var t=e.type,a=e.memoizedProps,n=e.stateNode;try{e:switch(t){case"button":case"input":case"select":case"textarea":a.autoFocus&&n.focus();break e;case"img":a.src?n.src=a.src:a.srcSet&&(n.srcset=a.srcSet)}}catch(i){Nt(e,e.return,i)}}function cf(e,t,a){try{var n=e.stateNode;bv(n,e.type,a,t),n[ga]=t}catch(i){Nt(e,e.return,i)}}function Kd(e){return e.tag===5||e.tag===3||e.tag===26||e.tag===27&&Ns(e.type)||e.tag===4}function uf(e){e:for(;;){for(;e.sibling===null;){if(e.return===null||Kd(e.return))return null;e=e.return}for(e.sibling.return=e.return,e=e.sibling;e.tag!==5&&e.tag!==6&&e.tag!==18;){if(e.tag===27&&Ns(e.type)||e.flags&2||e.child===null||e.tag===4)continue e;e.child.return=e,e=e.child}if(!(e.flags&2))return e.stateNode}}function ff(e,t,a){var n=e.tag;if(n===5||n===6)e=e.stateNode,t?(a.nodeType===9?a.body:a.nodeName==="HTML"?a.ownerDocument.body:a).insertBefore(e,t):(t=a.nodeType===9?a.body:a.nodeName==="HTML"?a.ownerDocument.body:a,t.appendChild(e),a=a._reactRootContainer,a!=null||t.onclick!==null||(t.onclick=to));else if(n!==4&&(n===27&&Ns(e.type)&&(a=e.stateNode,t=null),e=e.child,e!==null))for(ff(e,t,a),e=e.sibling;e!==null;)ff(e,t,a),e=e.sibling}function M0(e,t,a){var n=e.tag;if(n===5||n===6)e=e.stateNode,t?a.insertBefore(e,t):a.appendChild(e);else if(n!==4&&(n===27&&Ns(e.type)&&(a=e.stateNode),e=e.child,e!==null))for(M0(e,t,a),e=e.sibling;e!==null;)M0(e,t,a),e=e.sibling}function Pd(e){var t=e.stateNode,a=e.memoizedProps;try{for(var n=e.type,i=t.attributes;i.length;)t.removeAttributeNode(i[0]);za(t,n,a),t[la]=e,t[ga]=a}catch(u){Nt(e,e.return,u)}}var jl=!1,fa=!1,hf=!1,Yd=typeof WeakSet=="function"?WeakSet:Set,wa=null;function ev(e,t){if(e=e.containerInfo,kf=V0,e=lc(e),ii(e)){if("selectionStart"in e)var a={start:e.selectionStart,end:e.selectionEnd};else e:{a=(a=e.ownerDocument)&&a.defaultView||window;var n=a.getSelection&&a.getSelection();if(n&&n.rangeCount!==0){a=n.anchorNode;var i=n.anchorOffset,u=n.focusNode;n=n.focusOffset;try{a.nodeType,u.nodeType}catch{a=null;break e}var p=0,w=-1,V=-1,ce=0,Te=0,Re=e,de=null;t:for(;;){for(var ge;Re!==a||i!==0&&Re.nodeType!==3||(w=p+i),Re!==u||n!==0&&Re.nodeType!==3||(V=p+n),Re.nodeType===3&&(p+=Re.nodeValue.length),(ge=Re.firstChild)!==null;)de=Re,Re=ge;for(;;){if(Re===e)break t;if(de===a&&++ce===i&&(w=p),de===u&&++Te===n&&(V=p),(ge=Re.nextSibling)!==null)break;Re=de,de=Re.parentNode}Re=ge}a=w===-1||V===-1?null:{start:w,end:V}}else a=null}a=a||{start:0,end:0}}else a=null;for(Uf={focusedElem:e,selectionRange:a},V0=!1,wa=t;wa!==null;)if(t=wa,e=t.child,(t.subtreeFlags&1028)!==0&&e!==null)e.return=t,wa=e;else for(;wa!==null;){switch(t=wa,u=t.alternate,e=t.flags,t.tag){case 0:if((e&4)!==0&&(e=t.updateQueue,e=e!==null?e.events:null,e!==null))for(a=0;a<e.length;a++)i=e[a],i.ref.impl=i.nextImpl;break;case 11:case 15:break;case 1:if((e&1024)!==0&&u!==null){e=void 0,a=t,i=u.memoizedProps,u=u.memoizedState,n=a.stateNode;try{var Ze=_i(a.type,i);e=n.getSnapshotBeforeUpdate(Ze,u),n.__reactInternalSnapshotBeforeUpdate=e}catch(at){Nt(a,a.return,at)}}break;case 3:if((e&1024)!==0){if(e=t.stateNode.containerInfo,a=e.nodeType,a===9)Hf(e);else if(a===1)switch(e.nodeName){case"HEAD":case"HTML":case"BODY":Hf(e);break;default:e.textContent=""}}break;case 5:case 26:case 27:case 6:case 4:case 17:break;default:if((e&1024)!==0)throw Error(c(163))}if(e=t.sibling,e!==null){e.return=t.return,wa=e;break}wa=t.return}}function Wd(e,t,a){var n=a.flags;switch(a.tag){case 0:case 11:case 15:ql(e,a),n&4&&Mc(5,a);break;case 1:if(ql(e,a),n&4)if(e=a.stateNode,t===null)try{e.componentDidMount()}catch(p){Nt(a,a.return,p)}else{var i=_i(a.type,t.memoizedProps);t=t.memoizedState;try{e.componentDidUpdate(i,t,e.__reactInternalSnapshotBeforeUpdate)}catch(p){Nt(a,a.return,p)}}n&64&&qd(a),n&512&&Sc(a,a.return);break;case 3:if(ql(e,a),n&64&&(e=a.updateQueue,e!==null)){if(t=null,a.child!==null)switch(a.child.tag){case 27:case 5:t=a.child.stateNode;break;case 1:t=a.child.stateNode}try{we(e,t)}catch(p){Nt(a,a.return,p)}}break;case 27:t===null&&n&4&&Pd(a);case 26:case 5:ql(e,a),t===null&&n&4&&Vd(a),n&512&&Sc(a,a.return);break;case 12:ql(e,a);break;case 31:ql(e,a),n&4&&Qd(e,a);break;case 13:ql(e,a),n&4&&Id(e,a),n&64&&(e=a.memoizedState,e!==null&&(e=e.dehydrated,e!==null&&(a=cv.bind(null,a),Ev(e,a))));break;case 22:if(n=a.memoizedState!==null||jl,!n){t=t!==null&&t.memoizedState!==null||fa,i=jl;var u=fa;jl=n,(fa=t)&&!u?Gl(e,a,(a.subtreeFlags&8772)!==0):ql(e,a),jl=i,fa=u}break;case 30:break;default:ql(e,a)}}function Xd(e){var t=e.alternate;t!==null&&(e.alternate=null,Xd(t)),e.child=null,e.deletions=null,e.sibling=null,e.tag===5&&(t=e.stateNode,t!==null&&Ys(t)),e.stateNode=null,e.return=null,e.dependencies=null,e.memoizedProps=null,e.memoizedState=null,e.pendingProps=null,e.stateNode=null,e.updateQueue=null}var Xt=null,sn=!1;function Fl(e,t,a){for(a=a.child;a!==null;)Zd(e,t,a),a=a.sibling}function Zd(e,t,a){if(oa&&typeof oa.onCommitFiberUnmount=="function")try{oa.onCommitFiberUnmount(pn,a)}catch{}switch(a.tag){case 26:fa||Qo(a,t),Fl(e,t,a),a.memoizedState?a.memoizedState.count--:a.stateNode&&(a=a.stateNode,a.parentNode.removeChild(a));break;case 27:fa||Qo(a,t);var n=Xt,i=sn;Ns(a.type)&&(Xt=a.stateNode,sn=!1),Fl(e,t,a),Dc(a.stateNode),Xt=n,sn=i;break;case 5:fa||Qo(a,t);case 6:if(n=Xt,i=sn,Xt=null,Fl(e,t,a),Xt=n,sn=i,Xt!==null)if(sn)try{(Xt.nodeType===9?Xt.body:Xt.nodeName==="HTML"?Xt.ownerDocument.body:Xt).removeChild(a.stateNode)}catch(u){Nt(a,t,u)}else try{Xt.removeChild(a.stateNode)}catch(u){Nt(a,t,u)}break;case 18:Xt!==null&&(sn?(e=Xt,qm(e.nodeType===9?e.body:e.nodeName==="HTML"?e.ownerDocument.body:e,a.stateNode),Dr(e)):qm(Xt,a.stateNode));break;case 4:n=Xt,i=sn,Xt=a.stateNode.containerInfo,sn=!0,Fl(e,t,a),Xt=n,sn=i;break;case 0:case 11:case 14:case 15:Ts(2,a,t),fa||Ts(4,a,t),Fl(e,t,a);break;case 1:fa||(Qo(a,t),n=a.stateNode,typeof n.componentWillUnmount=="function"&&Gd(a,t,n)),Fl(e,t,a);break;case 21:Fl(e,t,a);break;case 22:fa=(n=fa)||a.memoizedState!==null,Fl(e,t,a),fa=n;break;default:Fl(e,t,a)}}function Qd(e,t){if(t.memoizedState===null&&(e=t.alternate,e!==null&&(e=e.memoizedState,e!==null))){e=e.dehydrated;try{Dr(e)}catch(a){Nt(t,t.return,a)}}}function Id(e,t){if(t.memoizedState===null&&(e=t.alternate,e!==null&&(e=e.memoizedState,e!==null&&(e=e.dehydrated,e!==null))))try{Dr(e)}catch(a){Nt(t,t.return,a)}}function tv(e){switch(e.tag){case 31:case 13:case 19:var t=e.stateNode;return t===null&&(t=e.stateNode=new Yd),t;case 22:return e=e.stateNode,t=e._retryCache,t===null&&(t=e._retryCache=new Yd),t;default:throw Error(c(435,e.tag))}}function S0(e,t){var a=tv(e);t.forEach(function(n){if(!a.has(n)){a.add(n);var i=uv.bind(null,e,n);n.then(i,i)}})}function rn(e,t){var a=t.deletions;if(a!==null)for(var n=0;n<a.length;n++){var i=a[n],u=e,p=t,w=p;e:for(;w!==null;){switch(w.tag){case 27:if(Ns(w.type)){Xt=w.stateNode,sn=!1;break e}break;case 5:Xt=w.stateNode,sn=!1;break e;case 3:case 4:Xt=w.stateNode.containerInfo,sn=!0;break e}w=w.return}if(Xt===null)throw Error(c(160));Zd(u,p,i),Xt=null,sn=!1,u=i.alternate,u!==null&&(u.return=null),i.return=null}if(t.subtreeFlags&13886)for(t=t.child;t!==null;)Jd(t,e),t=t.sibling}var mo=null;function Jd(e,t){var a=e.alternate,n=e.flags;switch(e.tag){case 0:case 11:case 14:case 15:rn(t,e),cn(e),n&4&&(Ts(3,e,e.return),Mc(3,e),Ts(5,e,e.return));break;case 1:rn(t,e),cn(e),n&512&&(fa||a===null||Qo(a,a.return)),n&64&&jl&&(e=e.updateQueue,e!==null&&(n=e.callbacks,n!==null&&(a=e.shared.hiddenCallbacks,e.shared.hiddenCallbacks=a===null?n:a.concat(n))));break;case 26:var i=mo;if(rn(t,e),cn(e),n&512&&(fa||a===null||Qo(a,a.return)),n&4){var u=a!==null?a.memoizedState:null;if(n=e.memoizedState,a===null)if(n===null)if(e.stateNode===null){e:{n=e.type,a=e.memoizedProps,i=i.ownerDocument||i;t:switch(n){case"title":u=i.getElementsByTagName("title")[0],(!u||u[ul]||u[la]||u.namespaceURI==="http://www.w3.org/2000/svg"||u.hasAttribute("itemprop"))&&(u=i.createElement(n),i.head.insertBefore(u,i.querySelector("head > title"))),za(u,n,a),u[la]=e,ta(u),n=u;break e;case"link":var p=Jm("link","href",i).get(n+(a.href||""));if(p){for(var w=0;w<p.length;w++)if(u=p[w],u.getAttribute("href")===(a.href==null||a.href===""?null:a.href)&&u.getAttribute("rel")===(a.rel==null?null:a.rel)&&u.getAttribute("title")===(a.title==null?null:a.title)&&u.getAttribute("crossorigin")===(a.crossOrigin==null?null:a.crossOrigin)){p.splice(w,1);break t}}u=i.createElement(n),za(u,n,a),i.head.appendChild(u);break;case"meta":if(p=Jm("meta","content",i).get(n+(a.content||""))){for(w=0;w<p.length;w++)if(u=p[w],u.getAttribute("content")===(a.content==null?null:""+a.content)&&u.getAttribute("name")===(a.name==null?null:a.name)&&u.getAttribute("property")===(a.property==null?null:a.property)&&u.getAttribute("http-equiv")===(a.httpEquiv==null?null:a.httpEquiv)&&u.getAttribute("charset")===(a.charSet==null?null:a.charSet)){p.splice(w,1);break t}}u=i.createElement(n),za(u,n,a),i.head.appendChild(u);break;default:throw Error(c(468,n))}u[la]=e,ta(u),n=u}e.stateNode=n}else $m(i,e.type,e.stateNode);else e.stateNode=Im(i,n,e.memoizedProps);else u!==n?(u===null?a.stateNode!==null&&(a=a.stateNode,a.parentNode.removeChild(a)):u.count--,n===null?$m(i,e.type,e.stateNode):Im(i,n,e.memoizedProps)):n===null&&e.stateNode!==null&&cf(e,e.memoizedProps,a.memoizedProps)}break;case 27:rn(t,e),cn(e),n&512&&(fa||a===null||Qo(a,a.return)),a!==null&&n&4&&cf(e,e.memoizedProps,a.memoizedProps);break;case 5:if(rn(t,e),cn(e),n&512&&(fa||a===null||Qo(a,a.return)),e.flags&32){i=e.stateNode;try{dl(i,"")}catch(Ze){Nt(e,e.return,Ze)}}n&4&&e.stateNode!=null&&(i=e.memoizedProps,cf(e,i,a!==null?a.memoizedProps:i)),n&1024&&(hf=!0);break;case 6:if(rn(t,e),cn(e),n&4){if(e.stateNode===null)throw Error(c(162));n=e.memoizedProps,a=e.stateNode;try{a.nodeValue=n}catch(Ze){Nt(e,e.return,Ze)}}break;case 3:if(j0=null,i=mo,mo=H0(t.containerInfo),rn(t,e),mo=i,cn(e),n&4&&a!==null&&a.memoizedState.isDehydrated)try{Dr(t.containerInfo)}catch(Ze){Nt(e,e.return,Ze)}hf&&(hf=!1,$d(e));break;case 4:n=mo,mo=H0(e.stateNode.containerInfo),rn(t,e),cn(e),mo=n;break;case 12:rn(t,e),cn(e);break;case 31:rn(t,e),cn(e),n&4&&(n=e.updateQueue,n!==null&&(e.updateQueue=null,S0(e,n)));break;case 13:rn(t,e),cn(e),e.child.flags&8192&&e.memoizedState!==null!=(a!==null&&a.memoizedState!==null)&&(C0=Et()),n&4&&(n=e.updateQueue,n!==null&&(e.updateQueue=null,S0(e,n)));break;case 22:i=e.memoizedState!==null;var V=a!==null&&a.memoizedState!==null,ce=jl,Te=fa;if(jl=ce||i,fa=Te||V,rn(t,e),fa=Te,jl=ce,cn(e),n&8192)e:for(t=e.stateNode,t._visibility=i?t._visibility&-2:t._visibility|1,i&&(a===null||V||jl||fa||zi(e)),a=null,t=e;;){if(t.tag===5||t.tag===26){if(a===null){V=a=t;try{if(u=V.stateNode,i)p=u.style,typeof p.setProperty=="function"?p.setProperty("display","none","important"):p.display="none";else{w=V.stateNode;var Re=V.memoizedProps.style,de=Re!=null&&Re.hasOwnProperty("display")?Re.display:null;w.style.display=de==null||typeof de=="boolean"?"":(""+de).trim()}}catch(Ze){Nt(V,V.return,Ze)}}}else if(t.tag===6){if(a===null){V=t;try{V.stateNode.nodeValue=i?"":V.memoizedProps}catch(Ze){Nt(V,V.return,Ze)}}}else if(t.tag===18){if(a===null){V=t;try{var ge=V.stateNode;i?Gm(ge,!0):Gm(V.stateNode,!1)}catch(Ze){Nt(V,V.return,Ze)}}}else if((t.tag!==22&&t.tag!==23||t.memoizedState===null||t===e)&&t.child!==null){t.child.return=t,t=t.child;continue}if(t===e)break e;for(;t.sibling===null;){if(t.return===null||t.return===e)break e;a===t&&(a=null),t=t.return}a===t&&(a=null),t.sibling.return=t.return,t=t.sibling}n&4&&(n=e.updateQueue,n!==null&&(a=n.retryQueue,a!==null&&(n.retryQueue=null,S0(e,a))));break;case 19:rn(t,e),cn(e),n&4&&(n=e.updateQueue,n!==null&&(e.updateQueue=null,S0(e,n)));break;case 30:break;case 21:break;default:rn(t,e),cn(e)}}function cn(e){var t=e.flags;if(t&2){try{for(var a,n=e.return;n!==null;){if(Kd(n)){a=n;break}n=n.return}if(a==null)throw Error(c(160));switch(a.tag){case 27:var i=a.stateNode,u=uf(e);M0(e,u,i);break;case 5:var p=a.stateNode;a.flags&32&&(dl(p,""),a.flags&=-33);var w=uf(e);M0(e,w,p);break;case 3:case 4:var V=a.stateNode.containerInfo,ce=uf(e);ff(e,ce,V);break;default:throw Error(c(161))}}catch(Te){Nt(e,e.return,Te)}e.flags&=-3}t&4096&&(e.flags&=-4097)}function $d(e){if(e.subtreeFlags&1024)for(e=e.child;e!==null;){var t=e;$d(t),t.tag===5&&t.flags&1024&&t.stateNode.reset(),e=e.sibling}}function ql(e,t){if(t.subtreeFlags&8772)for(t=t.child;t!==null;)Wd(e,t.alternate,t),t=t.sibling}function zi(e){for(e=e.child;e!==null;){var t=e;switch(t.tag){case 0:case 11:case 14:case 15:Ts(4,t,t.return),zi(t);break;case 1:Qo(t,t.return);var a=t.stateNode;typeof a.componentWillUnmount=="function"&&Gd(t,t.return,a),zi(t);break;case 27:Dc(t.stateNode);case 26:case 5:Qo(t,t.return),zi(t);break;case 22:t.memoizedState===null&&zi(t);break;case 30:zi(t);break;default:zi(t)}e=e.sibling}}function Gl(e,t,a){for(a=a&&(t.subtreeFlags&8772)!==0,t=t.child;t!==null;){var n=t.alternate,i=e,u=t,p=u.flags;switch(u.tag){case 0:case 11:case 15:Gl(i,u,a),Mc(4,u);break;case 1:if(Gl(i,u,a),n=u,i=n.stateNode,typeof i.componentDidMount=="function")try{i.componentDidMount()}catch(ce){Nt(n,n.return,ce)}if(n=u,i=n.updateQueue,i!==null){var w=n.stateNode;try{var V=i.shared.hiddenCallbacks;if(V!==null)for(i.shared.hiddenCallbacks=null,i=0;i<V.length;i++)he(V[i],w)}catch(ce){Nt(n,n.return,ce)}}a&&p&64&&qd(u),Sc(u,u.return);break;case 27:Pd(u);case 26:case 5:Gl(i,u,a),a&&n===null&&p&4&&Vd(u),Sc(u,u.return);break;case 12:Gl(i,u,a);break;case 31:Gl(i,u,a),a&&p&4&&Qd(i,u);break;case 13:Gl(i,u,a),a&&p&4&&Id(i,u);break;case 22:u.memoizedState===null&&Gl(i,u,a),Sc(u,u.return);break;case 30:break;default:Gl(i,u,a)}t=t.sibling}}function df(e,t){var a=null;e!==null&&e.memoizedState!==null&&e.memoizedState.cachePool!==null&&(a=e.memoizedState.cachePool.pool),e=null,t.memoizedState!==null&&t.memoizedState.cachePool!==null&&(e=t.memoizedState.cachePool.pool),e!==a&&(e!=null&&e.refCount++,a!=null&&Go(a))}function mf(e,t){e=null,t.alternate!==null&&(e=t.alternate.memoizedState.cache),t=t.memoizedState.cache,t!==e&&(t.refCount++,e!=null&&Go(e))}function po(e,t,a,n){if(t.subtreeFlags&10256)for(t=t.child;t!==null;)em(e,t,a,n),t=t.sibling}function em(e,t,a,n){var i=t.flags;switch(t.tag){case 0:case 11:case 15:po(e,t,a,n),i&2048&&Mc(9,t);break;case 1:po(e,t,a,n);break;case 3:po(e,t,a,n),i&2048&&(e=null,t.alternate!==null&&(e=t.alternate.memoizedState.cache),t=t.memoizedState.cache,t!==e&&(t.refCount++,e!=null&&Go(e)));break;case 12:if(i&2048){po(e,t,a,n),e=t.stateNode;try{var u=t.memoizedProps,p=u.id,w=u.onPostCommit;typeof w=="function"&&w(p,t.alternate===null?"mount":"update",e.passiveEffectDuration,-0)}catch(V){Nt(t,t.return,V)}}else po(e,t,a,n);break;case 31:po(e,t,a,n);break;case 13:po(e,t,a,n);break;case 23:break;case 22:u=t.stateNode,p=t.alternate,t.memoizedState!==null?u._visibility&2?po(e,t,a,n):Tc(e,t):u._visibility&2?po(e,t,a,n):(u._visibility|=2,br(e,t,a,n,(t.subtreeFlags&10256)!==0||!1)),i&2048&&df(p,t);break;case 24:po(e,t,a,n),i&2048&&mf(t.alternate,t);break;default:po(e,t,a,n)}}function br(e,t,a,n,i){for(i=i&&((t.subtreeFlags&10256)!==0||!1),t=t.child;t!==null;){var u=e,p=t,w=a,V=n,ce=p.flags;switch(p.tag){case 0:case 11:case 15:br(u,p,w,V,i),Mc(8,p);break;case 23:break;case 22:var Te=p.stateNode;p.memoizedState!==null?Te._visibility&2?br(u,p,w,V,i):Tc(u,p):(Te._visibility|=2,br(u,p,w,V,i)),i&&ce&2048&&df(p.alternate,p);break;case 24:br(u,p,w,V,i),i&&ce&2048&&mf(p.alternate,p);break;default:br(u,p,w,V,i)}t=t.sibling}}function Tc(e,t){if(t.subtreeFlags&10256)for(t=t.child;t!==null;){var a=e,n=t,i=n.flags;switch(n.tag){case 22:Tc(a,n),i&2048&&df(n.alternate,n);break;case 24:Tc(a,n),i&2048&&mf(n.alternate,n);break;default:Tc(a,n)}t=t.sibling}}var Cc=8192;function Mr(e,t,a){if(e.subtreeFlags&Cc)for(e=e.child;e!==null;)tm(e,t,a),e=e.sibling}function tm(e,t,a){switch(e.tag){case 26:Mr(e,t,a),e.flags&Cc&&e.memoizedState!==null&&qv(a,mo,e.memoizedState,e.memoizedProps);break;case 5:Mr(e,t,a);break;case 3:case 4:var n=mo;mo=H0(e.stateNode.containerInfo),Mr(e,t,a),mo=n;break;case 22:e.memoizedState===null&&(n=e.alternate,n!==null&&n.memoizedState!==null?(n=Cc,Cc=16777216,Mr(e,t,a),Cc=n):Mr(e,t,a));break;default:Mr(e,t,a)}}function am(e){var t=e.alternate;if(t!==null&&(e=t.child,e!==null)){t.child=null;do t=e.sibling,e.sibling=null,e=t;while(e!==null)}}function _c(e){var t=e.deletions;if((e.flags&16)!==0){if(t!==null)for(var a=0;a<t.length;a++){var n=t[a];wa=n,om(n,e)}am(e)}if(e.subtreeFlags&10256)for(e=e.child;e!==null;)nm(e),e=e.sibling}function nm(e){switch(e.tag){case 0:case 11:case 15:_c(e),e.flags&2048&&Ts(9,e,e.return);break;case 3:_c(e);break;case 12:_c(e);break;case 22:var t=e.stateNode;e.memoizedState!==null&&t._visibility&2&&(e.return===null||e.return.tag!==13)?(t._visibility&=-3,T0(e)):_c(e);break;default:_c(e)}}function T0(e){var t=e.deletions;if((e.flags&16)!==0){if(t!==null)for(var a=0;a<t.length;a++){var n=t[a];wa=n,om(n,e)}am(e)}for(e=e.child;e!==null;){switch(t=e,t.tag){case 0:case 11:case 15:Ts(8,t,t.return),T0(t);break;case 22:a=t.stateNode,a._visibility&2&&(a._visibility&=-3,T0(t));break;default:T0(t)}e=e.sibling}}function om(e,t){for(;wa!==null;){var a=wa;switch(a.tag){case 0:case 11:case 15:Ts(8,a,t);break;case 23:case 22:if(a.memoizedState!==null&&a.memoizedState.cachePool!==null){var n=a.memoizedState.cachePool.pool;n!=null&&n.refCount++}break;case 24:Go(a.memoizedState.cache)}if(n=a.child,n!==null)n.return=a,wa=n;else e:for(a=e;wa!==null;){n=wa;var i=n.sibling,u=n.return;if(Xd(n),n===a){wa=null;break e}if(i!==null){i.return=u,wa=i;break e}wa=u}}}var av={getCacheForType:function(e){var t=ma(Wt),a=t.data.get(e);return a===void 0&&(a=e(),t.data.set(e,a)),a},cacheSignal:function(){return ma(Wt).controller.signal}},nv=typeof WeakMap=="function"?WeakMap:Map,At=0,jt=null,vt=null,wt=0,Rt=0,Sn=null,Cs=!1,Sr=!1,pf=!1,Vl=0,aa=0,_s=0,Ai=0,vf=0,Tn=0,Tr=0,zc=null,un=null,gf=!1,C0=0,lm=0,_0=1/0,z0=null,zs=null,va=0,As=null,Cr=null,Kl=0,yf=0,xf=null,sm=null,Ac=0,wf=null;function Cn(){return(At&2)!==0&&wt!==0?wt&-wt:U.T!==null?_f():qr()}function im(){if(Tn===0)if((wt&536870912)===0||ht){var e=Xa;Xa<<=1,(Xa&3932160)===0&&(Xa=262144),Tn=e}else Tn=536870912;return e=Le.current,e!==null&&(e.flags|=32),Tn}function fn(e,t,a){(e===jt&&(Rt===2||Rt===9)||e.cancelPendingCommit!==null)&&(_r(e,0),Es(e,wt,Tn,!1)),Vs(e,a),((At&2)===0||e!==jt)&&(e===jt&&((At&2)===0&&(Ai|=a),aa===4&&Es(e,wt,Tn,!1)),Io(e))}function rm(e,t,a){if((At&6)!==0)throw Error(c(327));var n=!a&&(t&127)===0&&(t&e.expiredLanes)===0||cl(e,t),i=n?sv(e,t):Mf(e,t,!0),u=n;do{if(i===0){Sr&&!n&&Es(e,t,0,!1);break}else{if(a=e.current.alternate,u&&!ov(a)){i=Mf(e,t,!1),u=!1;continue}if(i===2){if(u=t,e.errorRecoveryDisabledLanes&u)var p=0;else p=e.pendingLanes&-536870913,p=p!==0?p:p&536870912?536870912:0;if(p!==0){t=p;e:{var w=e;i=zc;var V=w.current.memoizedState.isDehydrated;if(V&&(_r(w,p).flags|=256),p=Mf(w,p,!1),p!==2){if(pf&&!V){w.errorRecoveryDisabledLanes|=u,Ai|=u,i=4;break e}u=un,un=i,u!==null&&(un===null?un=u:un.push.apply(un,u))}i=p}if(u=!1,i!==2)continue}}if(i===1){_r(e,0),Es(e,t,0,!0);break}e:{switch(n=e,u=i,u){case 0:case 1:throw Error(c(345));case 4:if((t&4194048)!==t)break;case 6:Es(n,t,Tn,!Cs);break e;case 2:un=null;break;case 3:case 5:break;default:throw Error(c(329))}if((t&62914560)===t&&(i=C0+300-Et(),10<i)){if(Es(n,t,Tn,!Cs),Gs(n,0,!0)!==0)break e;Kl=t,n.timeoutHandle=jm(cm.bind(null,n,a,un,z0,gf,t,Tn,Ai,Tr,Cs,u,"Throttled",-0,0),i);break e}cm(n,a,un,z0,gf,t,Tn,Ai,Tr,Cs,u,null,-0,0)}}break}while(!0);Io(e)}function cm(e,t,a,n,i,u,p,w,V,ce,Te,Re,de,ge){if(e.timeoutHandle=-1,Re=t.subtreeFlags,Re&8192||(Re&16785408)===16785408){Re={stylesheets:null,count:0,imgCount:0,imgBytes:0,suspenseyImages:[],waitingForImages:!0,waitingForViewTransition:!1,unsuspend:to},tm(t,u,Re);var Ze=(u&62914560)===u?C0-Et():(u&4194048)===u?lm-Et():0;if(Ze=Gv(Re,Ze),Ze!==null){Kl=u,e.cancelPendingCommit=Ze(gm.bind(null,e,t,u,a,n,i,p,w,V,Te,Re,null,de,ge)),Es(e,u,p,!ce);return}}gm(e,t,u,a,n,i,p,w,V)}function ov(e){for(var t=e;;){var a=t.tag;if((a===0||a===11||a===15)&&t.flags&16384&&(a=t.updateQueue,a!==null&&(a=a.stores,a!==null)))for(var n=0;n<a.length;n++){var i=a[n],u=i.getSnapshot;i=i.value;try{if(!Oa(u(),i))return!1}catch{return!1}}if(a=t.child,t.subtreeFlags&16384&&a!==null)a.return=t,t=a;else{if(t===e)break;for(;t.sibling===null;){if(t.return===null||t.return===e)return!0;t=t.return}t.sibling.return=t.return,t=t.sibling}}return!0}function Es(e,t,a,n){t&=~vf,t&=~Ai,e.suspendedLanes|=t,e.pingedLanes&=~t,n&&(e.warmLanes|=t),n=e.expirationTimes;for(var i=t;0<i;){var u=31-da(i),p=1<<u;n[u]=-1,i&=~p}a!==0&&Fr(e,a,t)}function A0(){return(At&6)===0?(Ec(0),!1):!0}function bf(){if(vt!==null){if(Rt===0)var e=vt.return;else e=vt,Gn=co=null,Fa(e),xa=null,Ms=0,e=vt;for(;e!==null;)Fd(e.alternate,e),e=e.return;vt=null}}function _r(e,t){var a=e.timeoutHandle;a!==-1&&(e.timeoutHandle=-1,Tv(a)),a=e.cancelPendingCommit,a!==null&&(e.cancelPendingCommit=null,a()),Kl=0,bf(),jt=e,vt=a=Ln(e.current,null),wt=t,Rt=0,Sn=null,Cs=!1,Sr=cl(e,t),pf=!1,Tr=Tn=vf=Ai=_s=aa=0,un=zc=null,gf=!1,(t&8)!==0&&(t|=t&32);var n=e.entangledLanes;if(n!==0)for(e=e.entanglements,n&=t;0<n;){var i=31-da(n),u=1<<i;t|=e[i],n&=~u}return Vl=t,zl(),a}function um(e,t){Fe=null,U.H=xc,t===Ul||t===Ol?(t=gc(),Rt=3):t===vc?(t=gc(),Rt=4):Rt=t===Ju?8:t!==null&&typeof t=="object"&&typeof t.then=="function"?6:1,Sn=t,vt===null&&(aa=1,g0(e,Ia(t,e.current)))}function fm(){var e=Le.current;return e===null?!0:(wt&4194048)===wt?je===null:(wt&62914560)===wt||(wt&536870912)!==0?e===je:!1}function hm(){var e=U.H;return U.H=xc,e===null?xc:e}function dm(){var e=U.A;return U.A=av,e}function E0(){aa=4,Cs||(wt&4194048)!==wt&&Le.current!==null||(Sr=!0),(_s&134217727)===0&&(Ai&134217727)===0||jt===null||Es(jt,wt,Tn,!1)}function Mf(e,t,a){var n=At;At|=2;var i=hm(),u=dm();(jt!==e||wt!==t)&&(z0=null,_r(e,t)),t=!1;var p=aa;e:do try{if(Rt!==0&&vt!==null){var w=vt,V=Sn;switch(Rt){case 8:bf(),p=6;break e;case 3:case 2:case 9:case 6:Le.current===null&&(t=!0);var ce=Rt;if(Rt=0,Sn=null,zr(e,w,V,ce),a&&Sr){p=0;break e}break;default:ce=Rt,Rt=0,Sn=null,zr(e,w,V,ce)}}lv(),p=aa;break}catch(Te){um(e,Te)}while(!0);return t&&e.shellSuspendCounter++,Gn=co=null,At=n,U.H=i,U.A=u,vt===null&&(jt=null,wt=0,zl()),p}function lv(){for(;vt!==null;)mm(vt)}function sv(e,t){var a=At;At|=2;var n=hm(),i=dm();jt!==e||wt!==t?(z0=null,_0=Et()+500,_r(e,t)):Sr=cl(e,t);e:do try{if(Rt!==0&&vt!==null){t=vt;var u=Sn;t:switch(Rt){case 1:Rt=0,Sn=null,zr(e,t,u,1);break;case 2:case 9:if(Mi(u)){Rt=0,Sn=null,pm(t);break}t=function(){Rt!==2&&Rt!==9||jt!==e||(Rt=7),Io(e)},u.then(t,t);break e;case 3:Rt=7;break e;case 4:Rt=5;break e;case 7:Mi(u)?(Rt=0,Sn=null,pm(t)):(Rt=0,Sn=null,zr(e,t,u,7));break;case 5:var p=null;switch(vt.tag){case 26:p=vt.memoizedState;case 5:case 27:var w=vt;if(p?e1(p):w.stateNode.complete){Rt=0,Sn=null;var V=w.sibling;if(V!==null)vt=V;else{var ce=w.return;ce!==null?(vt=ce,R0(ce)):vt=null}break t}}Rt=0,Sn=null,zr(e,t,u,5);break;case 6:Rt=0,Sn=null,zr(e,t,u,6);break;case 8:bf(),aa=6;break e;default:throw Error(c(462))}}iv();break}catch(Te){um(e,Te)}while(!0);return Gn=co=null,U.H=n,U.A=i,At=a,vt!==null?0:(jt=null,wt=0,zl(),aa)}function iv(){for(;vt!==null&&!hn();)mm(vt)}function mm(e){var t=Ld(e.alternate,e,Vl);e.memoizedProps=e.pendingProps,t===null?R0(e):vt=t}function pm(e){var t=e,a=t.alternate;switch(t.tag){case 15:case 0:t=Dd(a,t,t.pendingProps,t.type,void 0,wt);break;case 11:t=Dd(a,t,t.pendingProps,t.type.render,t.ref,wt);break;case 5:Fa(t);default:Fd(a,t),t=vt=mi(t,Vl),t=Ld(a,t,Vl)}e.memoizedProps=e.pendingProps,t===null?R0(e):vt=t}function zr(e,t,a,n){Gn=co=null,Fa(t),xa=null,Ms=0;var i=t.return;try{if(Zp(e,i,t,a,wt)){aa=1,g0(e,Ia(a,e.current)),vt=null;return}}catch(u){if(i!==null)throw vt=i,u;aa=1,g0(e,Ia(a,e.current)),vt=null;return}t.flags&32768?(ht||n===1?e=!0:Sr||(wt&536870912)!==0?e=!1:(Cs=e=!0,(n===2||n===9||n===3||n===6)&&(n=Le.current,n!==null&&n.tag===13&&(n.flags|=16384))),vm(t,e)):R0(t)}function R0(e){var t=e;do{if((t.flags&32768)!==0){vm(t,Cs);return}e=t.return;var a=Jp(t.alternate,t,Vl);if(a!==null){vt=a;return}if(t=t.sibling,t!==null){vt=t;return}vt=t=e}while(t!==null);aa===0&&(aa=5)}function vm(e,t){do{var a=$p(e.alternate,e);if(a!==null){a.flags&=32767,vt=a;return}if(a=e.return,a!==null&&(a.flags|=32768,a.subtreeFlags=0,a.deletions=null),!t&&(e=e.sibling,e!==null)){vt=e;return}vt=e=a}while(e!==null);aa=6,vt=null}function gm(e,t,a,n,i,u,p,w,V){e.cancelPendingCommit=null;do N0();while(va!==0);if((At&6)!==0)throw Error(c(327));if(t!==null){if(t===e.current)throw Error(c(177));if(u=t.lanes|t.childLanes,u|=hi,Qc(e,a,u,p,w,V),e===jt&&(vt=jt=null,wt=0),Cr=t,As=e,Kl=a,yf=u,xf=i,sm=n,(t.subtreeFlags&10256)!==0||(t.flags&10256)!==0?(e.callbackNode=null,e.callbackPriority=0,fv(Wa,function(){return Mm(),null})):(e.callbackNode=null,e.callbackPriority=0),n=(t.flags&13878)!==0,(t.subtreeFlags&13878)!==0||n){n=U.T,U.T=null,i=K.p,K.p=2,p=At,At|=4;try{ev(e,t,a)}finally{At=p,K.p=i,U.T=n}}va=1,ym(),xm(),wm()}}function ym(){if(va===1){va=0;var e=As,t=Cr,a=(t.flags&13878)!==0;if((t.subtreeFlags&13878)!==0||a){a=U.T,U.T=null;var n=K.p;K.p=2;var i=At;At|=4;try{Jd(t,e);var u=Uf,p=lc(e.containerInfo),w=u.focusedElem,V=u.selectionRange;if(p!==w&&w&&w.ownerDocument&&oc(w.ownerDocument.documentElement,w)){if(V!==null&&ii(w)){var ce=V.start,Te=V.end;if(Te===void 0&&(Te=ce),"selectionStart"in w)w.selectionStart=ce,w.selectionEnd=Math.min(Te,w.value.length);else{var Re=w.ownerDocument||document,de=Re&&Re.defaultView||window;if(de.getSelection){var ge=de.getSelection(),Ze=w.textContent.length,at=Math.min(V.start,Ze),Ht=V.end===void 0?at:Math.min(V.end,Ze);!ge.extend&&at>Ht&&(p=Ht,Ht=at,at=p);var ae=tr(w,at),X=tr(w,Ht);if(ae&&X&&(ge.rangeCount!==1||ge.anchorNode!==ae.node||ge.anchorOffset!==ae.offset||ge.focusNode!==X.node||ge.focusOffset!==X.offset)){var re=Re.createRange();re.setStart(ae.node,ae.offset),ge.removeAllRanges(),at>Ht?(ge.addRange(re),ge.extend(X.node,X.offset)):(re.setEnd(X.node,X.offset),ge.addRange(re))}}}}for(Re=[],ge=w;ge=ge.parentNode;)ge.nodeType===1&&Re.push({element:ge,left:ge.scrollLeft,top:ge.scrollTop});for(typeof w.focus=="function"&&w.focus(),w=0;w<Re.length;w++){var Ae=Re[w];Ae.element.scrollLeft=Ae.left,Ae.element.scrollTop=Ae.top}}V0=!!kf,Uf=kf=null}finally{At=i,K.p=n,U.T=a}}e.current=t,va=2}}function xm(){if(va===2){va=0;var e=As,t=Cr,a=(t.flags&8772)!==0;if((t.subtreeFlags&8772)!==0||a){a=U.T,U.T=null;var n=K.p;K.p=2;var i=At;At|=4;try{Wd(e,t.alternate,t)}finally{At=i,K.p=n,U.T=a}}va=3}}function wm(){if(va===4||va===3){va=0,Na();var e=As,t=Cr,a=Kl,n=sm;(t.subtreeFlags&10256)!==0||(t.flags&10256)!==0?va=5:(va=0,Cr=As=null,bm(e,e.pendingLanes));var i=e.pendingLanes;if(i===0&&(zs=null),os(a),t=t.stateNode,oa&&typeof oa.onCommitFiberRoot=="function")try{oa.onCommitFiberRoot(pn,t,void 0,(t.current.flags&128)===128)}catch{}if(n!==null){t=U.T,i=K.p,K.p=2,U.T=null;try{for(var u=e.onRecoverableError,p=0;p<n.length;p++){var w=n[p];u(w.value,{componentStack:w.stack})}}finally{U.T=t,K.p=i}}(Kl&3)!==0&&N0(),Io(e),i=e.pendingLanes,(a&261930)!==0&&(i&42)!==0?e===wf?Ac++:(Ac=0,wf=e):Ac=0,Ec(0)}}function bm(e,t){(e.pooledCacheLanes&=t)===0&&(t=e.pooledCache,t!=null&&(e.pooledCache=null,Go(t)))}function N0(){return ym(),xm(),wm(),Mm()}function Mm(){if(va!==5)return!1;var e=As,t=yf;yf=0;var a=os(Kl),n=U.T,i=K.p;try{K.p=32>a?32:a,U.T=null,a=xf,xf=null;var u=As,p=Kl;if(va=0,Cr=As=null,Kl=0,(At&6)!==0)throw Error(c(331));var w=At;if(At|=4,nm(u.current),em(u,u.current,p,a),At=w,Ec(0,!1),oa&&typeof oa.onPostCommitFiberRoot=="function")try{oa.onPostCommitFiberRoot(pn,u)}catch{}return!0}finally{K.p=i,U.T=n,bm(e,t)}}function Sm(e,t,a){t=Ia(a,t),t=Iu(e.stateNode,t,2),e=H(e,t,2),e!==null&&(Vs(e,2),Io(e))}function Nt(e,t,a){if(e.tag===3)Sm(e,e,a);else for(;t!==null;){if(t.tag===3){Sm(t,e,a);break}else if(t.tag===1){var n=t.stateNode;if(typeof t.type.getDerivedStateFromError=="function"||typeof n.componentDidCatch=="function"&&(zs===null||!zs.has(n))){e=Ia(a,e),a=Td(2),n=H(t,a,2),n!==null&&(Cd(a,n,t,e),Vs(n,2),Io(n));break}}t=t.return}}function Sf(e,t,a){var n=e.pingCache;if(n===null){n=e.pingCache=new nv;var i=new Set;n.set(t,i)}else i=n.get(t),i===void 0&&(i=new Set,n.set(t,i));i.has(a)||(pf=!0,i.add(a),e=rv.bind(null,e,t,a),t.then(e,e))}function rv(e,t,a){var n=e.pingCache;n!==null&&n.delete(t),e.pingedLanes|=e.suspendedLanes&a,e.warmLanes&=~a,jt===e&&(wt&a)===a&&(aa===4||aa===3&&(wt&62914560)===wt&&300>Et()-C0?(At&2)===0&&_r(e,0):vf|=a,Tr===wt&&(Tr=0)),Io(e)}function Tm(e,t){t===0&&(t=Zc()),e=lo(e,t),e!==null&&(Vs(e,t),Io(e))}function cv(e){var t=e.memoizedState,a=0;t!==null&&(a=t.retryLane),Tm(e,a)}function uv(e,t){var a=0;switch(e.tag){case 31:case 13:var n=e.stateNode,i=e.memoizedState;i!==null&&(a=i.retryLane);break;case 19:n=e.stateNode;break;case 22:n=e.stateNode._retryCache;break;default:throw Error(c(314))}n!==null&&n.delete(t),Tm(e,a)}function fv(e,t){return ia(e,t)}var D0=null,Ar=null,Tf=!1,k0=!1,Cf=!1,Rs=0;function Io(e){e!==Ar&&e.next===null&&(Ar===null?D0=Ar=e:Ar=Ar.next=e),k0=!0,Tf||(Tf=!0,dv())}function Ec(e,t){if(!Cf&&k0){Cf=!0;do for(var a=!1,n=D0;n!==null;){if(e!==0){var i=n.pendingLanes;if(i===0)var u=0;else{var p=n.suspendedLanes,w=n.pingedLanes;u=(1<<31-da(42|e)+1)-1,u&=i&~(p&~w),u=u&201326741?u&201326741|1:u?u|2:0}u!==0&&(a=!0,Am(n,u))}else u=wt,u=Gs(n,n===jt?u:0,n.cancelPendingCommit!==null||n.timeoutHandle!==-1),(u&3)===0||cl(n,u)||(a=!0,Am(n,u));n=n.next}while(a);Cf=!1}}function hv(){Cm()}function Cm(){k0=Tf=!1;var e=0;Rs!==0&&Sv()&&(e=Rs);for(var t=Et(),a=null,n=D0;n!==null;){var i=n.next,u=_m(n,t);u===0?(n.next=null,a===null?D0=i:a.next=i,i===null&&(Ar=a)):(a=n,(e!==0||(u&3)!==0)&&(k0=!0)),n=i}va!==0&&va!==5||Ec(e),Rs!==0&&(Rs=0)}function _m(e,t){for(var a=e.suspendedLanes,n=e.pingedLanes,i=e.expirationTimes,u=e.pendingLanes&-62914561;0<u;){var p=31-da(u),w=1<<p,V=i[p];V===-1?((w&a)===0||(w&n)!==0)&&(i[p]=En(w,t)):V<=t&&(e.expiredLanes|=w),u&=~w}if(t=jt,a=wt,a=Gs(e,e===t?a:0,e.cancelPendingCommit!==null||e.timeoutHandle!==-1),n=e.callbackNode,a===0||e===t&&(Rt===2||Rt===9)||e.cancelPendingCommit!==null)return n!==null&&n!==null&&na(n),e.callbackNode=null,e.callbackPriority=0;if((a&3)===0||cl(e,a)){if(t=a&-a,t===e.callbackPriority)return t;switch(n!==null&&na(n),os(a)){case 2:case 8:a=Da;break;case 32:a=Wa;break;case 268435456:a=ka;break;default:a=Wa}return n=zm.bind(null,e),a=ia(a,n),e.callbackPriority=t,e.callbackNode=a,t}return n!==null&&n!==null&&na(n),e.callbackPriority=2,e.callbackNode=null,2}function zm(e,t){if(va!==0&&va!==5)return e.callbackNode=null,e.callbackPriority=0,null;var a=e.callbackNode;if(N0()&&e.callbackNode!==a)return null;var n=wt;return n=Gs(e,e===jt?n:0,e.cancelPendingCommit!==null||e.timeoutHandle!==-1),n===0?null:(rm(e,n,t),_m(e,Et()),e.callbackNode!=null&&e.callbackNode===a?zm.bind(null,e):null)}function Am(e,t){if(N0())return null;rm(e,t,!0)}function dv(){Cv(function(){(At&6)!==0?ia(ra,hv):Cm()})}function _f(){if(Rs===0){var e=Dl;e===0&&(e=Ua,Ua<<=1,(Ua&261888)===0&&(Ua=256)),Rs=e}return Rs}function Em(e){return e==null||typeof e=="symbol"||typeof e=="boolean"?null:typeof e=="function"?e:pl(""+e)}function Rm(e,t){var a=t.ownerDocument.createElement("input");return a.name=t.name,a.value=t.value,e.id&&a.setAttribute("form",e.id),t.parentNode.insertBefore(a,t),e=new FormData(e),a.parentNode.removeChild(a),e}function mv(e,t,a,n,i){if(t==="submit"&&a&&a.stateNode===i){var u=Em((i[ga]||null).action),p=n.submitter;p&&(t=(t=p[ga]||null)?Em(t.formAction):p.getAttribute("formAction"),t!==null&&(u=t,p=null));var w=new Js("action","action",null,n,i);e.push({event:w,listeners:[{instance:null,listener:function(){if(n.defaultPrevented){if(Rs!==0){var V=p?Rm(i,p):new FormData(i);Pu(a,{pending:!0,data:V,method:i.method,action:u},null,V)}}else typeof u=="function"&&(w.preventDefault(),V=p?Rm(i,p):new FormData(i),Pu(a,{pending:!0,data:V,method:i.method,action:u},u,V))},currentTarget:i}]})}}for(var zf=0;zf<ui.length;zf++){var Af=ui[zf],pv=Af.toLowerCase(),vv=Af[0].toUpperCase()+Af.slice(1);xn(pv,"on"+vv)}xn(nr,"onAnimationEnd"),xn(ic,"onAnimationIteration"),xn(rc,"onAnimationStart"),xn("dblclick","onDoubleClick"),xn("focusin","onFocus"),xn("focusout","onBlur"),xn(Hu,"onTransitionRun"),xn(ci,"onTransitionStart"),xn(Lu,"onTransitionCancel"),xn(cc,"onTransitionEnd"),zo("onMouseEnter",["mouseout","mouseover"]),zo("onMouseLeave",["mouseout","mouseover"]),zo("onPointerEnter",["pointerout","pointerover"]),zo("onPointerLeave",["pointerout","pointerover"]),eo("onChange","change click focusin focusout input keydown keyup selectionchange".split(" ")),eo("onSelect","focusout contextmenu dragend focusin keydown keyup mousedown mouseup selectionchange".split(" ")),eo("onBeforeInput",["compositionend","keypress","textInput","paste"]),eo("onCompositionEnd","compositionend focusout keydown keypress keyup mousedown".split(" ")),eo("onCompositionStart","compositionstart focusout keydown keypress keyup mousedown".split(" ")),eo("onCompositionUpdate","compositionupdate focusout keydown keypress keyup mousedown".split(" "));var Rc="abort canplay canplaythrough durationchange emptied encrypted ended error loadeddata loadedmetadata loadstart pause play playing progress ratechange resize seeked seeking stalled suspend timeupdate volumechange waiting".split(" "),gv=new Set("beforetoggle cancel close invalid load scroll scrollend toggle".split(" ").concat(Rc));function Nm(e,t){t=(t&4)!==0;for(var a=0;a<e.length;a++){var n=e[a],i=n.event;n=n.listeners;e:{var u=void 0;if(t)for(var p=n.length-1;0<=p;p--){var w=n[p],V=w.instance,ce=w.currentTarget;if(w=w.listener,V!==u&&i.isPropagationStopped())break e;u=w,i.currentTarget=ce;try{u(i)}catch(Te){fi(Te)}i.currentTarget=null,u=V}else for(p=0;p<n.length;p++){if(w=n[p],V=w.instance,ce=w.currentTarget,w=w.listener,V!==u&&i.isPropagationStopped())break e;u=w,i.currentTarget=ce;try{u(i)}catch(Te){fi(Te)}i.currentTarget=null,u=V}}}}function gt(e,t){var a=t[Ps];a===void 0&&(a=t[Ps]=new Set);var n=e+"__bubble";a.has(n)||(Dm(t,e,2,!1),a.add(n))}function Ef(e,t,a){var n=0;t&&(n|=4),Dm(a,e,n,t)}var U0="_reactListening"+Math.random().toString(36).slice(2);function Rf(e){if(!e[U0]){e[U0]=!0,qi.forEach(function(a){a!=="selectionchange"&&(gv.has(a)||Ef(a,!1,e),Ef(a,!0,e))});var t=e.nodeType===9?e:e.ownerDocument;t===null||t[U0]||(t[U0]=!0,Ef("selectionchange",!1,t))}}function Dm(e,t,a,n){switch(i1(t)){case 2:var i=Pv;break;case 8:i=Yv;break;default:i=Pf}a=i.bind(null,t,a,e),i=void 0,!Qs||t!=="touchstart"&&t!=="touchmove"&&t!=="wheel"||(i=!0),n?i!==void 0?e.addEventListener(t,a,{capture:!0,passive:i}):e.addEventListener(t,a,!0):i!==void 0?e.addEventListener(t,a,{passive:i}):e.addEventListener(t,a,!1)}function Nf(e,t,a,n,i){var u=n;if((t&1)===0&&(t&2)===0&&n!==null)e:for(;;){if(n===null)return;var p=n.tag;if(p===3||p===4){var w=n.stateNode.containerInfo;if(w===i)break;if(p===4)for(p=n.return;p!==null;){var V=p.tag;if((V===3||V===4)&&p.stateNode.containerInfo===i)return;p=p.return}for(;w!==null;){if(p=To(w),p===null)return;if(V=p.tag,V===5||V===6||V===26||V===27){n=u=p;continue e}w=w.parentNode}}n=n.return}Yr(function(){var ce=u,Te=st(a),Re=[];e:{var de=uc.get(e);if(de!==void 0){var ge=Js,Ze=e;switch(e){case"keypress":if(gl(a)===0)break e;case"keydown":case"keyup":ge=o0;break;case"focusin":Ze="focus",ge=xl;break;case"focusout":Ze="blur",ge=xl;break;case"beforeblur":case"afterblur":ge=xl;break;case"click":if(a.button===2)break e;case"auxclick":case"dblclick":case"mousedown":case"mousemove":case"mouseup":case"mouseout":case"mouseover":case"contextmenu":ge=Zr;break;case"drag":case"dragend":case"dragenter":case"dragexit":case"dragleave":case"dragover":case"dragstart":case"drop":ge=On;break;case"touchcancel":case"touchend":case"touchmove":case"touchstart":ge=s0;break;case nr:case ic:case rc:ge=Qr;break;case cc:ge=Nu;break;case"scroll":case"scrollend":ge=Cu;break;case"wheel":ge=ds;break;case"copy":case"cut":case"paste":ge=t0;break;case"gotpointercapture":case"lostpointercapture":case"pointercancel":case"pointerdown":case"pointermove":case"pointerout":case"pointerover":case"pointerup":ge=l0;break;case"toggle":case"beforetoggle":ge=$r}var at=(t&4)!==0,Ht=!at&&(e==="scroll"||e==="scrollend"),ae=at?de!==null?de+"Capture":null:de;at=[];for(var X=ce,re;X!==null;){var Ae=X;if(re=Ae.stateNode,Ae=Ae.tag,Ae!==5&&Ae!==26&&Ae!==27||re===null||ae===null||(Ae=vl(X,ae),Ae!=null&&at.push(Nc(X,Ae,re))),Ht)break;X=X.return}0<at.length&&(de=new ge(de,Ze,null,a,Te),Re.push({event:de,listeners:at}))}}if((t&7)===0){e:{if(de=e==="mouseover"||e==="pointerover",ge=e==="mouseout"||e==="pointerout",de&&a!==lt&&(Ze=a.relatedTarget||a.fromElement)&&(To(Ze)||Ze[$n]))break e;if((ge||de)&&(de=Te.window===Te?Te:(de=Te.ownerDocument)?de.defaultView||de.parentWindow:window,ge?(Ze=a.relatedTarget||a.toElement,ge=ce,Ze=Ze?To(Ze):null,Ze!==null&&(Ht=f(Ze),at=Ze.tag,Ze!==Ht||at!==5&&at!==27&&at!==6)&&(Ze=null)):(ge=null,Ze=ce),ge!==Ze)){if(at=Zr,Ae="onMouseLeave",ae="onMouseEnter",X="mouse",(e==="pointerout"||e==="pointerover")&&(at=l0,Ae="onPointerLeave",ae="onPointerEnter",X="pointer"),Ht=ge==null?de:fl(ge),re=Ze==null?de:fl(Ze),de=new at(Ae,X+"leave",ge,a,Te),de.target=Ht,de.relatedTarget=re,Ae=null,To(Te)===ce&&(at=new at(ae,X+"enter",Ze,a,Te),at.target=re,at.relatedTarget=Ht,Ae=at),Ht=Ae,ge&&Ze)t:{for(at=yv,ae=ge,X=Ze,re=0,Ae=ae;Ae;Ae=at(Ae))re++;Ae=0;for(var $e=X;$e;$e=at($e))Ae++;for(;0<re-Ae;)ae=at(ae),re--;for(;0<Ae-re;)X=at(X),Ae--;for(;re--;){if(ae===X||X!==null&&ae===X.alternate){at=ae;break t}ae=at(ae),X=at(X)}at=null}else at=null;ge!==null&&km(Re,de,ge,at,!1),Ze!==null&&Ht!==null&&km(Re,Ht,Ze,at,!0)}}e:{if(de=ce?fl(ce):window,ge=de.nodeName&&de.nodeName.toLowerCase(),ge==="select"||ge==="input"&&de.type==="file")var _t=ni;else if(Ji(de))if(ac)_t=nc;else{_t=ps;var Ie=li}else ge=de.nodeName,!ge||ge.toLowerCase()!=="input"||de.type!=="checkbox"&&de.type!=="radio"?ce&&Pi(ce.elementType)&&(_t=ni):_t=Bu;if(_t&&(_t=_t(e,ce))){$i(Re,_t,a,Te);break e}Ie&&Ie(e,de,ce),e==="focusout"&&ce&&de.type==="number"&&ce.memoizedProps.value!=null&&Eo(de,"number",de.value)}switch(Ie=ce?fl(ce):window,e){case"focusin":(Ji(Ie)||Ie.contentEditable==="true")&&(Za=Ie,ri=ce,no=null);break;case"focusout":no=ri=Za=null;break;case"mousedown":Cl=!0;break;case"contextmenu":case"mouseup":case"dragend":Cl=!1,ar(Re,a,Te);break;case"selectionchange":if(sc)break;case"keydown":case"keyup":ar(Re,a,Te)}var ut;if(ei)e:{switch(e){case"compositionstart":var bt="onCompositionStart";break e;case"compositionend":bt="onCompositionEnd";break e;case"compositionupdate":bt="onCompositionUpdate";break e}bt=void 0}else Oo?ai(e,a)&&(bt="onCompositionEnd"):e==="keydown"&&a.keyCode===229&&(bt="onCompositionStart");bt&&(r0&&a.locale!=="ko"&&(Oo||bt!=="onCompositionStart"?bt==="onCompositionEnd"&&Oo&&(ut=hs()):(gn=Te,Wi="value"in gn?gn.value:gn.textContent,Oo=!0)),Ie=O0(ce,bt),0<Ie.length&&(bt=new a0(bt,e,null,a,Te),Re.push({event:bt,listeners:Ie}),ut?bt.data=ut:(ut=c0(a),ut!==null&&(bt.data=ut)))),(ut=ku?Uu(e,a):u0(e,a))&&(bt=O0(ce,"onBeforeInput"),0<bt.length&&(Ie=new a0("onBeforeInput","beforeinput",null,a,Te),Re.push({event:Ie,listeners:bt}),Ie.data=ut)),mv(Re,e,ce,a,Te)}Nm(Re,t)})}function Nc(e,t,a){return{instance:e,listener:t,currentTarget:a}}function O0(e,t){for(var a=t+"Capture",n=[];e!==null;){var i=e,u=i.stateNode;if(i=i.tag,i!==5&&i!==26&&i!==27||u===null||(i=vl(e,a),i!=null&&n.unshift(Nc(e,i,u)),i=vl(e,t),i!=null&&n.push(Nc(e,i,u))),e.tag===3)return n;e=e.return}return[]}function yv(e){if(e===null)return null;do e=e.return;while(e&&e.tag!==5&&e.tag!==27);return e||null}function km(e,t,a,n,i){for(var u=t._reactName,p=[];a!==null&&a!==n;){var w=a,V=w.alternate,ce=w.stateNode;if(w=w.tag,V!==null&&V===n)break;w!==5&&w!==26&&w!==27||ce===null||(V=ce,i?(ce=vl(a,u),ce!=null&&p.unshift(Nc(a,ce,V))):i||(ce=vl(a,u),ce!=null&&p.push(Nc(a,ce,V)))),a=a.return}p.length!==0&&e.push({event:t,listeners:p})}var xv=/\r\n?/g,wv=/\u0000|\uFFFD/g;function Um(e){return(typeof e=="string"?e:""+e).replace(xv,`
`).replace(wv,"")}function Om(e,t){return t=Um(t),Um(e)===t}function Bt(e,t,a,n,i,u){switch(a){case"children":typeof n=="string"?t==="body"||t==="textarea"&&n===""||dl(e,n):(typeof n=="number"||typeof n=="bigint")&&t!=="body"&&dl(e,""+n);break;case"className":ss(e,"class",n);break;case"tabIndex":ss(e,"tabindex",n);break;case"dir":case"role":case"viewBox":case"width":case"height":ss(e,a,n);break;case"style":Xs(e,n,u);break;case"data":if(t!=="object"){ss(e,"data",n);break}case"src":case"href":if(n===""&&(t!=="a"||a!=="href")){e.removeAttribute(a);break}if(n==null||typeof n=="function"||typeof n=="symbol"||typeof n=="boolean"){e.removeAttribute(a);break}n=pl(""+n),e.setAttribute(a,n);break;case"action":case"formAction":if(typeof n=="function"){e.setAttribute(a,"javascript:throw new Error('A React form was unexpectedly submitted. If you called form.submit() manually, consider using form.requestSubmit() instead. If you\\'re trying to use event.stopPropagation() in a submit event handler, consider also calling event.preventDefault().')");break}else typeof u=="function"&&(a==="formAction"?(t!=="input"&&Bt(e,t,"name",i.name,i,null),Bt(e,t,"formEncType",i.formEncType,i,null),Bt(e,t,"formMethod",i.formMethod,i,null),Bt(e,t,"formTarget",i.formTarget,i,null)):(Bt(e,t,"encType",i.encType,i,null),Bt(e,t,"method",i.method,i,null),Bt(e,t,"target",i.target,i,null)));if(n==null||typeof n=="symbol"||typeof n=="boolean"){e.removeAttribute(a);break}n=pl(""+n),e.setAttribute(a,n);break;case"onClick":n!=null&&(e.onclick=to);break;case"onScroll":n!=null&&gt("scroll",e);break;case"onScrollEnd":n!=null&&gt("scrollend",e);break;case"dangerouslySetInnerHTML":if(n!=null){if(typeof n!="object"||!("__html"in n))throw Error(c(61));if(a=n.__html,a!=null){if(i.children!=null)throw Error(c(60));e.innerHTML=a}}break;case"multiple":e.multiple=n&&typeof n!="function"&&typeof n!="symbol";break;case"muted":e.muted=n&&typeof n!="function"&&typeof n!="symbol";break;case"suppressContentEditableWarning":case"suppressHydrationWarning":case"defaultValue":case"defaultChecked":case"innerHTML":case"ref":break;case"autoFocus":break;case"xlinkHref":if(n==null||typeof n=="function"||typeof n=="boolean"||typeof n=="symbol"){e.removeAttribute("xlink:href");break}a=pl(""+n),e.setAttributeNS("http://www.w3.org/1999/xlink","xlink:href",a);break;case"contentEditable":case"spellCheck":case"draggable":case"value":case"autoReverse":case"externalResourcesRequired":case"focusable":case"preserveAlpha":n!=null&&typeof n!="function"&&typeof n!="symbol"?e.setAttribute(a,""+n):e.removeAttribute(a);break;case"inert":case"allowFullScreen":case"async":case"autoPlay":case"controls":case"default":case"defer":case"disabled":case"disablePictureInPicture":case"disableRemotePlayback":case"formNoValidate":case"hidden":case"loop":case"noModule":case"noValidate":case"open":case"playsInline":case"readOnly":case"required":case"reversed":case"scoped":case"seamless":case"itemScope":n&&typeof n!="function"&&typeof n!="symbol"?e.setAttribute(a,""):e.removeAttribute(a);break;case"capture":case"download":n===!0?e.setAttribute(a,""):n!==!1&&n!=null&&typeof n!="function"&&typeof n!="symbol"?e.setAttribute(a,n):e.removeAttribute(a);break;case"cols":case"rows":case"size":case"span":n!=null&&typeof n!="function"&&typeof n!="symbol"&&!isNaN(n)&&1<=n?e.setAttribute(a,n):e.removeAttribute(a);break;case"rowSpan":case"start":n==null||typeof n=="function"||typeof n=="symbol"||isNaN(n)?e.removeAttribute(a):e.setAttribute(a,n);break;case"popover":gt("beforetoggle",e),gt("toggle",e),ls(e,"popover",n);break;case"xlinkActuate":Dn(e,"http://www.w3.org/1999/xlink","xlink:actuate",n);break;case"xlinkArcrole":Dn(e,"http://www.w3.org/1999/xlink","xlink:arcrole",n);break;case"xlinkRole":Dn(e,"http://www.w3.org/1999/xlink","xlink:role",n);break;case"xlinkShow":Dn(e,"http://www.w3.org/1999/xlink","xlink:show",n);break;case"xlinkTitle":Dn(e,"http://www.w3.org/1999/xlink","xlink:title",n);break;case"xlinkType":Dn(e,"http://www.w3.org/1999/xlink","xlink:type",n);break;case"xmlBase":Dn(e,"http://www.w3.org/XML/1998/namespace","xml:base",n);break;case"xmlLang":Dn(e,"http://www.w3.org/XML/1998/namespace","xml:lang",n);break;case"xmlSpace":Dn(e,"http://www.w3.org/XML/1998/namespace","xml:space",n);break;case"is":ls(e,"is",n);break;case"innerText":case"textContent":break;default:(!(2<a.length)||a[0]!=="o"&&a[0]!=="O"||a[1]!=="n"&&a[1]!=="N")&&(a=Tu.get(a)||a,ls(e,a,n))}}function Df(e,t,a,n,i,u){switch(a){case"style":Xs(e,n,u);break;case"dangerouslySetInnerHTML":if(n!=null){if(typeof n!="object"||!("__html"in n))throw Error(c(61));if(a=n.__html,a!=null){if(i.children!=null)throw Error(c(60));e.innerHTML=a}}break;case"children":typeof n=="string"?dl(e,n):(typeof n=="number"||typeof n=="bigint")&&dl(e,""+n);break;case"onScroll":n!=null&&gt("scroll",e);break;case"onScrollEnd":n!=null&&gt("scrollend",e);break;case"onClick":n!=null&&(e.onclick=to);break;case"suppressContentEditableWarning":case"suppressHydrationWarning":case"innerHTML":case"ref":break;case"innerText":case"textContent":break;default:if(!Gi.hasOwnProperty(a))e:{if(a[0]==="o"&&a[1]==="n"&&(i=a.endsWith("Capture"),t=a.slice(2,i?a.length-7:void 0),u=e[ga]||null,u=u!=null?u[a]:null,typeof u=="function"&&e.removeEventListener(t,u,i),typeof n=="function")){typeof u!="function"&&u!==null&&(a in e?e[a]=null:e.hasAttribute(a)&&e.removeAttribute(a)),e.addEventListener(t,n,i);break e}a in e?e[a]=n:n===!0?e.setAttribute(a,""):ls(e,a,n)}}}function za(e,t,a){switch(t){case"div":case"span":case"svg":case"path":case"a":case"g":case"p":case"li":break;case"img":gt("error",e),gt("load",e);var n=!1,i=!1,u;for(u in a)if(a.hasOwnProperty(u)){var p=a[u];if(p!=null)switch(u){case"src":n=!0;break;case"srcSet":i=!0;break;case"children":case"dangerouslySetInnerHTML":throw Error(c(137,t));default:Bt(e,t,u,p,a,null)}}i&&Bt(e,t,"srcSet",a.srcSet,a,null),n&&Bt(e,t,"src",a.src,a,null);return;case"input":gt("invalid",e);var w=u=p=i=null,V=null,ce=null;for(n in a)if(a.hasOwnProperty(n)){var Te=a[n];if(Te!=null)switch(n){case"name":i=Te;break;case"type":p=Te;break;case"checked":V=Te;break;case"defaultChecked":ce=Te;break;case"value":u=Te;break;case"defaultValue":w=Te;break;case"children":case"dangerouslySetInnerHTML":if(Te!=null)throw Error(c(137,t));break;default:Bt(e,t,n,Te,a,null)}}cs(e,u,w,V,ce,p,i,!1);return;case"select":gt("invalid",e),n=p=u=null;for(i in a)if(a.hasOwnProperty(i)&&(w=a[i],w!=null))switch(i){case"value":u=w;break;case"defaultValue":p=w;break;case"multiple":n=w;default:Bt(e,t,i,w,a,null)}t=u,a=p,e.multiple=!!n,t!=null?Ro(e,!!n,t,!1):a!=null&&Ro(e,!!n,a,!0);return;case"textarea":gt("invalid",e),u=i=n=null;for(p in a)if(a.hasOwnProperty(p)&&(w=a[p],w!=null))switch(p){case"value":n=w;break;case"defaultValue":i=w;break;case"children":u=w;break;case"dangerouslySetInnerHTML":if(w!=null)throw Error(c(91));break;default:Bt(e,t,p,w,a,null)}hl(e,n,i,u);return;case"option":for(V in a)if(a.hasOwnProperty(V)&&(n=a[V],n!=null))switch(V){case"selected":e.selected=n&&typeof n!="function"&&typeof n!="symbol";break;default:Bt(e,t,V,n,a,null)}return;case"dialog":gt("beforetoggle",e),gt("toggle",e),gt("cancel",e),gt("close",e);break;case"iframe":case"object":gt("load",e);break;case"video":case"audio":for(n=0;n<Rc.length;n++)gt(Rc[n],e);break;case"image":gt("error",e),gt("load",e);break;case"details":gt("toggle",e);break;case"embed":case"source":case"link":gt("error",e),gt("load",e);case"area":case"base":case"br":case"col":case"hr":case"keygen":case"meta":case"param":case"track":case"wbr":case"menuitem":for(ce in a)if(a.hasOwnProperty(ce)&&(n=a[ce],n!=null))switch(ce){case"children":case"dangerouslySetInnerHTML":throw Error(c(137,t));default:Bt(e,t,ce,n,a,null)}return;default:if(Pi(t)){for(Te in a)a.hasOwnProperty(Te)&&(n=a[Te],n!==void 0&&Df(e,t,Te,n,a,void 0));return}}for(w in a)a.hasOwnProperty(w)&&(n=a[w],n!=null&&Bt(e,t,w,n,a,null))}function bv(e,t,a,n){switch(t){case"div":case"span":case"svg":case"path":case"a":case"g":case"p":case"li":break;case"input":var i=null,u=null,p=null,w=null,V=null,ce=null,Te=null;for(ge in a){var Re=a[ge];if(a.hasOwnProperty(ge)&&Re!=null)switch(ge){case"checked":break;case"value":break;case"defaultValue":V=Re;default:n.hasOwnProperty(ge)||Bt(e,t,ge,null,n,Re)}}for(var de in n){var ge=n[de];if(Re=a[de],n.hasOwnProperty(de)&&(ge!=null||Re!=null))switch(de){case"type":u=ge;break;case"name":i=ge;break;case"checked":ce=ge;break;case"defaultChecked":Te=ge;break;case"value":p=ge;break;case"defaultValue":w=ge;break;case"children":case"dangerouslySetInnerHTML":if(ge!=null)throw Error(c(137,t));break;default:ge!==Re&&Bt(e,t,de,ge,n,Re)}}$a(e,p,w,V,ce,Te,u,i);return;case"select":ge=p=w=de=null;for(u in a)if(V=a[u],a.hasOwnProperty(u)&&V!=null)switch(u){case"value":break;case"multiple":ge=V;default:n.hasOwnProperty(u)||Bt(e,t,u,null,n,V)}for(i in n)if(u=n[i],V=a[i],n.hasOwnProperty(i)&&(u!=null||V!=null))switch(i){case"value":de=u;break;case"defaultValue":w=u;break;case"multiple":p=u;default:u!==V&&Bt(e,t,i,u,n,V)}t=w,a=p,n=ge,de!=null?Ro(e,!!a,de,!1):!!n!=!!a&&(t!=null?Ro(e,!!a,t,!0):Ro(e,!!a,a?[]:"",!1));return;case"textarea":ge=de=null;for(w in a)if(i=a[w],a.hasOwnProperty(w)&&i!=null&&!n.hasOwnProperty(w))switch(w){case"value":break;case"children":break;default:Bt(e,t,w,null,n,i)}for(p in n)if(i=n[p],u=a[p],n.hasOwnProperty(p)&&(i!=null||u!=null))switch(p){case"value":de=i;break;case"defaultValue":ge=i;break;case"children":break;case"dangerouslySetInnerHTML":if(i!=null)throw Error(c(91));break;default:i!==u&&Bt(e,t,p,i,n,u)}Pr(e,de,ge);return;case"option":for(var Ze in a)if(de=a[Ze],a.hasOwnProperty(Ze)&&de!=null&&!n.hasOwnProperty(Ze))switch(Ze){case"selected":e.selected=!1;break;default:Bt(e,t,Ze,null,n,de)}for(V in n)if(de=n[V],ge=a[V],n.hasOwnProperty(V)&&de!==ge&&(de!=null||ge!=null))switch(V){case"selected":e.selected=de&&typeof de!="function"&&typeof de!="symbol";break;default:Bt(e,t,V,de,n,ge)}return;case"img":case"link":case"area":case"base":case"br":case"col":case"embed":case"hr":case"keygen":case"meta":case"param":case"source":case"track":case"wbr":case"menuitem":for(var at in a)de=a[at],a.hasOwnProperty(at)&&de!=null&&!n.hasOwnProperty(at)&&Bt(e,t,at,null,n,de);for(ce in n)if(de=n[ce],ge=a[ce],n.hasOwnProperty(ce)&&de!==ge&&(de!=null||ge!=null))switch(ce){case"children":case"dangerouslySetInnerHTML":if(de!=null)throw Error(c(137,t));break;default:Bt(e,t,ce,de,n,ge)}return;default:if(Pi(t)){for(var Ht in a)de=a[Ht],a.hasOwnProperty(Ht)&&de!==void 0&&!n.hasOwnProperty(Ht)&&Df(e,t,Ht,void 0,n,de);for(Te in n)de=n[Te],ge=a[Te],!n.hasOwnProperty(Te)||de===ge||de===void 0&&ge===void 0||Df(e,t,Te,de,n,ge);return}}for(var ae in a)de=a[ae],a.hasOwnProperty(ae)&&de!=null&&!n.hasOwnProperty(ae)&&Bt(e,t,ae,null,n,de);for(Re in n)de=n[Re],ge=a[Re],!n.hasOwnProperty(Re)||de===ge||de==null&&ge==null||Bt(e,t,Re,de,n,ge)}function Bm(e){switch(e){case"css":case"script":case"font":case"img":case"image":case"input":case"link":return!0;default:return!1}}function Mv(){if(typeof performance.getEntriesByType=="function"){for(var e=0,t=0,a=performance.getEntriesByType("resource"),n=0;n<a.length;n++){var i=a[n],u=i.transferSize,p=i.initiatorType,w=i.duration;if(u&&w&&Bm(p)){for(p=0,w=i.responseEnd,n+=1;n<a.length;n++){var V=a[n],ce=V.startTime;if(ce>w)break;var Te=V.transferSize,Re=V.initiatorType;Te&&Bm(Re)&&(V=V.responseEnd,p+=Te*(V<w?1:(w-ce)/(V-ce)))}if(--n,t+=8*(u+p)/(i.duration/1e3),e++,10<e)break}}if(0<e)return t/e/1e6}return navigator.connection&&(e=navigator.connection.downlink,typeof e=="number")?e:5}var kf=null,Uf=null;function B0(e){return e.nodeType===9?e:e.ownerDocument}function Hm(e){switch(e){case"http://www.w3.org/2000/svg":return 1;case"http://www.w3.org/1998/Math/MathML":return 2;default:return 0}}function Lm(e,t){if(e===0)switch(t){case"svg":return 1;case"math":return 2;default:return 0}return e===1&&t==="foreignObject"?0:e}function Of(e,t){return e==="textarea"||e==="noscript"||typeof t.children=="string"||typeof t.children=="number"||typeof t.children=="bigint"||typeof t.dangerouslySetInnerHTML=="object"&&t.dangerouslySetInnerHTML!==null&&t.dangerouslySetInnerHTML.__html!=null}var Bf=null;function Sv(){var e=window.event;return e&&e.type==="popstate"?e===Bf?!1:(Bf=e,!0):(Bf=null,!1)}var jm=typeof setTimeout=="function"?setTimeout:void 0,Tv=typeof clearTimeout=="function"?clearTimeout:void 0,Fm=typeof Promise=="function"?Promise:void 0,Cv=typeof queueMicrotask=="function"?queueMicrotask:typeof Fm<"u"?function(e){return Fm.resolve(null).then(e).catch(_v)}:jm;function _v(e){setTimeout(function(){throw e})}function Ns(e){return e==="head"}function qm(e,t){var a=t,n=0;do{var i=a.nextSibling;if(e.removeChild(a),i&&i.nodeType===8)if(a=i.data,a==="/$"||a==="/&"){if(n===0){e.removeChild(i),Dr(t);return}n--}else if(a==="$"||a==="$?"||a==="$~"||a==="$!"||a==="&")n++;else if(a==="html")Dc(e.ownerDocument.documentElement);else if(a==="head"){a=e.ownerDocument.head,Dc(a);for(var u=a.firstChild;u;){var p=u.nextSibling,w=u.nodeName;u[ul]||w==="SCRIPT"||w==="STYLE"||w==="LINK"&&u.rel.toLowerCase()==="stylesheet"||a.removeChild(u),u=p}}else a==="body"&&Dc(e.ownerDocument.body);a=i}while(a);Dr(t)}function Gm(e,t){var a=e;e=0;do{var n=a.nextSibling;if(a.nodeType===1?t?(a._stashedDisplay=a.style.display,a.style.display="none"):(a.style.display=a._stashedDisplay||"",a.getAttribute("style")===""&&a.removeAttribute("style")):a.nodeType===3&&(t?(a._stashedText=a.nodeValue,a.nodeValue=""):a.nodeValue=a._stashedText||""),n&&n.nodeType===8)if(a=n.data,a==="/$"){if(e===0)break;e--}else a!=="$"&&a!=="$?"&&a!=="$~"&&a!=="$!"||e++;a=n}while(a)}function Hf(e){var t=e.firstChild;for(t&&t.nodeType===10&&(t=t.nextSibling);t;){var a=t;switch(t=t.nextSibling,a.nodeName){case"HTML":case"HEAD":case"BODY":Hf(a),Ys(a);continue;case"SCRIPT":case"STYLE":continue;case"LINK":if(a.rel.toLowerCase()==="stylesheet")continue}e.removeChild(a)}}function zv(e,t,a,n){for(;e.nodeType===1;){var i=a;if(e.nodeName.toLowerCase()!==t.toLowerCase()){if(!n&&(e.nodeName!=="INPUT"||e.type!=="hidden"))break}else if(n){if(!e[ul])switch(t){case"meta":if(!e.hasAttribute("itemprop"))break;return e;case"link":if(u=e.getAttribute("rel"),u==="stylesheet"&&e.hasAttribute("data-precedence"))break;if(u!==i.rel||e.getAttribute("href")!==(i.href==null||i.href===""?null:i.href)||e.getAttribute("crossorigin")!==(i.crossOrigin==null?null:i.crossOrigin)||e.getAttribute("title")!==(i.title==null?null:i.title))break;return e;case"style":if(e.hasAttribute("data-precedence"))break;return e;case"script":if(u=e.getAttribute("src"),(u!==(i.src==null?null:i.src)||e.getAttribute("type")!==(i.type==null?null:i.type)||e.getAttribute("crossorigin")!==(i.crossOrigin==null?null:i.crossOrigin))&&u&&e.hasAttribute("async")&&!e.hasAttribute("itemprop"))break;return e;default:return e}}else if(t==="input"&&e.type==="hidden"){var u=i.name==null?null:""+i.name;if(i.type==="hidden"&&e.getAttribute("name")===u)return e}else return e;if(e=Yn(e.nextSibling),e===null)break}return null}function Av(e,t,a){if(t==="")return null;for(;e.nodeType!==3;)if((e.nodeType!==1||e.nodeName!=="INPUT"||e.type!=="hidden")&&!a||(e=Yn(e.nextSibling),e===null))return null;return e}function Vm(e,t){for(;e.nodeType!==8;)if((e.nodeType!==1||e.nodeName!=="INPUT"||e.type!=="hidden")&&!t||(e=Yn(e.nextSibling),e===null))return null;return e}function Lf(e){return e.data==="$?"||e.data==="$~"}function jf(e){return e.data==="$!"||e.data==="$?"&&e.ownerDocument.readyState!=="loading"}function Ev(e,t){var a=e.ownerDocument;if(e.data==="$~")e._reactRetry=t;else if(e.data!=="$?"||a.readyState!=="loading")t();else{var n=function(){t(),a.removeEventListener("DOMContentLoaded",n)};a.addEventListener("DOMContentLoaded",n),e._reactRetry=n}}function Yn(e){for(;e!=null;e=e.nextSibling){var t=e.nodeType;if(t===1||t===3)break;if(t===8){if(t=e.data,t==="$"||t==="$!"||t==="$?"||t==="$~"||t==="&"||t==="F!"||t==="F")break;if(t==="/$"||t==="/&")return null}}return e}var Ff=null;function Km(e){e=e.nextSibling;for(var t=0;e;){if(e.nodeType===8){var a=e.data;if(a==="/$"||a==="/&"){if(t===0)return Yn(e.nextSibling);t--}else a!=="$"&&a!=="$!"&&a!=="$?"&&a!=="$~"&&a!=="&"||t++}e=e.nextSibling}return null}function Pm(e){e=e.previousSibling;for(var t=0;e;){if(e.nodeType===8){var a=e.data;if(a==="$"||a==="$!"||a==="$?"||a==="$~"||a==="&"){if(t===0)return e;t--}else a!=="/$"&&a!=="/&"||t++}e=e.previousSibling}return null}function Ym(e,t,a){switch(t=B0(a),e){case"html":if(e=t.documentElement,!e)throw Error(c(452));return e;case"head":if(e=t.head,!e)throw Error(c(453));return e;case"body":if(e=t.body,!e)throw Error(c(454));return e;default:throw Error(c(451))}}function Dc(e){for(var t=e.attributes;t.length;)e.removeAttributeNode(t[0]);Ys(e)}var Wn=new Map,Wm=new Set;function H0(e){return typeof e.getRootNode=="function"?e.getRootNode():e.nodeType===9?e:e.ownerDocument}var Pl=K.d;K.d={f:Rv,r:Nv,D:Dv,C:kv,L:Uv,m:Ov,X:Hv,S:Bv,M:Lv};function Rv(){var e=Pl.f(),t=A0();return e||t}function Nv(e){var t=Co(e);t!==null&&t.tag===5&&t.type==="form"?ud(t):Pl.r(e)}var Er=typeof document>"u"?null:document;function Xm(e,t,a){var n=Er;if(n&&typeof t=="string"&&t){var i=nt(t);i='link[rel="'+e+'"][href="'+i+'"]',typeof a=="string"&&(i+='[crossorigin="'+a+'"]'),Wm.has(i)||(Wm.add(i),e={rel:e,crossOrigin:a,href:t},n.querySelector(i)===null&&(t=n.createElement("link"),za(t,"link",e),ta(t),n.head.appendChild(t)))}}function Dv(e){Pl.D(e),Xm("dns-prefetch",e,null)}function kv(e,t){Pl.C(e,t),Xm("preconnect",e,t)}function Uv(e,t,a){Pl.L(e,t,a);var n=Er;if(n&&e&&t){var i='link[rel="preload"][as="'+nt(t)+'"]';t==="image"&&a&&a.imageSrcSet?(i+='[imagesrcset="'+nt(a.imageSrcSet)+'"]',typeof a.imageSizes=="string"&&(i+='[imagesizes="'+nt(a.imageSizes)+'"]')):i+='[href="'+nt(e)+'"]';var u=i;switch(t){case"style":u=Rr(e);break;case"script":u=Nr(e)}Wn.has(u)||(e=b({rel:"preload",href:t==="image"&&a&&a.imageSrcSet?void 0:e,as:t},a),Wn.set(u,e),n.querySelector(i)!==null||t==="style"&&n.querySelector(kc(u))||t==="script"&&n.querySelector(Uc(u))||(t=n.createElement("link"),za(t,"link",e),ta(t),n.head.appendChild(t)))}}function Ov(e,t){Pl.m(e,t);var a=Er;if(a&&e){var n=t&&typeof t.as=="string"?t.as:"script",i='link[rel="modulepreload"][as="'+nt(n)+'"][href="'+nt(e)+'"]',u=i;switch(n){case"audioworklet":case"paintworklet":case"serviceworker":case"sharedworker":case"worker":case"script":u=Nr(e)}if(!Wn.has(u)&&(e=b({rel:"modulepreload",href:e},t),Wn.set(u,e),a.querySelector(i)===null)){switch(n){case"audioworklet":case"paintworklet":case"serviceworker":case"sharedworker":case"worker":case"script":if(a.querySelector(Uc(u)))return}n=a.createElement("link"),za(n,"link",e),ta(n),a.head.appendChild(n)}}}function Bv(e,t,a){Pl.S(e,t,a);var n=Er;if(n&&e){var i=_o(n).hoistableStyles,u=Rr(e);t=t||"default";var p=i.get(u);if(!p){var w={loading:0,preload:null};if(p=n.querySelector(kc(u)))w.loading=5;else{e=b({rel:"stylesheet",href:e,"data-precedence":t},a),(a=Wn.get(u))&&qf(e,a);var V=p=n.createElement("link");ta(V),za(V,"link",e),V._p=new Promise(function(ce,Te){V.onload=ce,V.onerror=Te}),V.addEventListener("load",function(){w.loading|=1}),V.addEventListener("error",function(){w.loading|=2}),w.loading|=4,L0(p,t,n)}p={type:"stylesheet",instance:p,count:1,state:w},i.set(u,p)}}}function Hv(e,t){Pl.X(e,t);var a=Er;if(a&&e){var n=_o(a).hoistableScripts,i=Nr(e),u=n.get(i);u||(u=a.querySelector(Uc(i)),u||(e=b({src:e,async:!0},t),(t=Wn.get(i))&&Gf(e,t),u=a.createElement("script"),ta(u),za(u,"link",e),a.head.appendChild(u)),u={type:"script",instance:u,count:1,state:null},n.set(i,u))}}function Lv(e,t){Pl.M(e,t);var a=Er;if(a&&e){var n=_o(a).hoistableScripts,i=Nr(e),u=n.get(i);u||(u=a.querySelector(Uc(i)),u||(e=b({src:e,async:!0,type:"module"},t),(t=Wn.get(i))&&Gf(e,t),u=a.createElement("script"),ta(u),za(u,"link",e),a.head.appendChild(u)),u={type:"script",instance:u,count:1,state:null},n.set(i,u))}}function Zm(e,t,a,n){var i=(i=ve.current)?H0(i):null;if(!i)throw Error(c(446));switch(e){case"meta":case"title":return null;case"style":return typeof a.precedence=="string"&&typeof a.href=="string"?(t=Rr(a.href),a=_o(i).hoistableStyles,n=a.get(t),n||(n={type:"style",instance:null,count:0,state:null},a.set(t,n)),n):{type:"void",instance:null,count:0,state:null};case"link":if(a.rel==="stylesheet"&&typeof a.href=="string"&&typeof a.precedence=="string"){e=Rr(a.href);var u=_o(i).hoistableStyles,p=u.get(e);if(p||(i=i.ownerDocument||i,p={type:"stylesheet",instance:null,count:0,state:{loading:0,preload:null}},u.set(e,p),(u=i.querySelector(kc(e)))&&!u._p&&(p.instance=u,p.state.loading=5),Wn.has(e)||(a={rel:"preload",as:"style",href:a.href,crossOrigin:a.crossOrigin,integrity:a.integrity,media:a.media,hrefLang:a.hrefLang,referrerPolicy:a.referrerPolicy},Wn.set(e,a),u||jv(i,e,a,p.state))),t&&n===null)throw Error(c(528,""));return p}if(t&&n!==null)throw Error(c(529,""));return null;case"script":return t=a.async,a=a.src,typeof a=="string"&&t&&typeof t!="function"&&typeof t!="symbol"?(t=Nr(a),a=_o(i).hoistableScripts,n=a.get(t),n||(n={type:"script",instance:null,count:0,state:null},a.set(t,n)),n):{type:"void",instance:null,count:0,state:null};default:throw Error(c(444,e))}}function Rr(e){return'href="'+nt(e)+'"'}function kc(e){return'link[rel="stylesheet"]['+e+"]"}function Qm(e){return b({},e,{"data-precedence":e.precedence,precedence:null})}function jv(e,t,a,n){e.querySelector('link[rel="preload"][as="style"]['+t+"]")?n.loading=1:(t=e.createElement("link"),n.preload=t,t.addEventListener("load",function(){return n.loading|=1}),t.addEventListener("error",function(){return n.loading|=2}),za(t,"link",a),ta(t),e.head.appendChild(t))}function Nr(e){return'[src="'+nt(e)+'"]'}function Uc(e){return"script[async]"+e}function Im(e,t,a){if(t.count++,t.instance===null)switch(t.type){case"style":var n=e.querySelector('style[data-href~="'+nt(a.href)+'"]');if(n)return t.instance=n,ta(n),n;var i=b({},a,{"data-href":a.href,"data-precedence":a.precedence,href:null,precedence:null});return n=(e.ownerDocument||e).createElement("style"),ta(n),za(n,"style",i),L0(n,a.precedence,e),t.instance=n;case"stylesheet":i=Rr(a.href);var u=e.querySelector(kc(i));if(u)return t.state.loading|=4,t.instance=u,ta(u),u;n=Qm(a),(i=Wn.get(i))&&qf(n,i),u=(e.ownerDocument||e).createElement("link"),ta(u);var p=u;return p._p=new Promise(function(w,V){p.onload=w,p.onerror=V}),za(u,"link",n),t.state.loading|=4,L0(u,a.precedence,e),t.instance=u;case"script":return u=Nr(a.src),(i=e.querySelector(Uc(u)))?(t.instance=i,ta(i),i):(n=a,(i=Wn.get(u))&&(n=b({},a),Gf(n,i)),e=e.ownerDocument||e,i=e.createElement("script"),ta(i),za(i,"link",n),e.head.appendChild(i),t.instance=i);case"void":return null;default:throw Error(c(443,t.type))}else t.type==="stylesheet"&&(t.state.loading&4)===0&&(n=t.instance,t.state.loading|=4,L0(n,a.precedence,e));return t.instance}function L0(e,t,a){for(var n=a.querySelectorAll('link[rel="stylesheet"][data-precedence],style[data-precedence]'),i=n.length?n[n.length-1]:null,u=i,p=0;p<n.length;p++){var w=n[p];if(w.dataset.precedence===t)u=w;else if(u!==i)break}u?u.parentNode.insertBefore(e,u.nextSibling):(t=a.nodeType===9?a.head:a,t.insertBefore(e,t.firstChild))}function qf(e,t){e.crossOrigin==null&&(e.crossOrigin=t.crossOrigin),e.referrerPolicy==null&&(e.referrerPolicy=t.referrerPolicy),e.title==null&&(e.title=t.title)}function Gf(e,t){e.crossOrigin==null&&(e.crossOrigin=t.crossOrigin),e.referrerPolicy==null&&(e.referrerPolicy=t.referrerPolicy),e.integrity==null&&(e.integrity=t.integrity)}var j0=null;function Jm(e,t,a){if(j0===null){var n=new Map,i=j0=new Map;i.set(a,n)}else i=j0,n=i.get(a),n||(n=new Map,i.set(a,n));if(n.has(e))return n;for(n.set(e,null),a=a.getElementsByTagName(e),i=0;i<a.length;i++){var u=a[i];if(!(u[ul]||u[la]||e==="link"&&u.getAttribute("rel")==="stylesheet")&&u.namespaceURI!=="http://www.w3.org/2000/svg"){var p=u.getAttribute(t)||"";p=e+p;var w=n.get(p);w?w.push(u):n.set(p,[u])}}return n}function $m(e,t,a){e=e.ownerDocument||e,e.head.insertBefore(a,t==="title"?e.querySelector("head > title"):null)}function Fv(e,t,a){if(a===1||t.itemProp!=null)return!1;switch(e){case"meta":case"title":return!0;case"style":if(typeof t.precedence!="string"||typeof t.href!="string"||t.href==="")break;return!0;case"link":if(typeof t.rel!="string"||typeof t.href!="string"||t.href===""||t.onLoad||t.onError)break;switch(t.rel){case"stylesheet":return e=t.disabled,typeof t.precedence=="string"&&e==null;default:return!0}case"script":if(t.async&&typeof t.async!="function"&&typeof t.async!="symbol"&&!t.onLoad&&!t.onError&&t.src&&typeof t.src=="string")return!0}return!1}function e1(e){return!(e.type==="stylesheet"&&(e.state.loading&3)===0)}function qv(e,t,a,n){if(a.type==="stylesheet"&&(typeof n.media!="string"||matchMedia(n.media).matches!==!1)&&(a.state.loading&4)===0){if(a.instance===null){var i=Rr(n.href),u=t.querySelector(kc(i));if(u){t=u._p,t!==null&&typeof t=="object"&&typeof t.then=="function"&&(e.count++,e=F0.bind(e),t.then(e,e)),a.state.loading|=4,a.instance=u,ta(u);return}u=t.ownerDocument||t,n=Qm(n),(i=Wn.get(i))&&qf(n,i),u=u.createElement("link"),ta(u);var p=u;p._p=new Promise(function(w,V){p.onload=w,p.onerror=V}),za(u,"link",n),a.instance=u}e.stylesheets===null&&(e.stylesheets=new Map),e.stylesheets.set(a,t),(t=a.state.preload)&&(a.state.loading&3)===0&&(e.count++,a=F0.bind(e),t.addEventListener("load",a),t.addEventListener("error",a))}}var Vf=0;function Gv(e,t){return e.stylesheets&&e.count===0&&G0(e,e.stylesheets),0<e.count||0<e.imgCount?function(a){var n=setTimeout(function(){if(e.stylesheets&&G0(e,e.stylesheets),e.unsuspend){var u=e.unsuspend;e.unsuspend=null,u()}},6e4+t);0<e.imgBytes&&Vf===0&&(Vf=62500*Mv());var i=setTimeout(function(){if(e.waitingForImages=!1,e.count===0&&(e.stylesheets&&G0(e,e.stylesheets),e.unsuspend)){var u=e.unsuspend;e.unsuspend=null,u()}},(e.imgBytes>Vf?50:800)+t);return e.unsuspend=a,function(){e.unsuspend=null,clearTimeout(n),clearTimeout(i)}}:null}function F0(){if(this.count--,this.count===0&&(this.imgCount===0||!this.waitingForImages)){if(this.stylesheets)G0(this,this.stylesheets);else if(this.unsuspend){var e=this.unsuspend;this.unsuspend=null,e()}}}var q0=null;function G0(e,t){e.stylesheets=null,e.unsuspend!==null&&(e.count++,q0=new Map,t.forEach(Vv,e),q0=null,F0.call(e))}function Vv(e,t){if(!(t.state.loading&4)){var a=q0.get(e);if(a)var n=a.get(null);else{a=new Map,q0.set(e,a);for(var i=e.querySelectorAll("link[data-precedence],style[data-precedence]"),u=0;u<i.length;u++){var p=i[u];(p.nodeName==="LINK"||p.getAttribute("media")!=="not all")&&(a.set(p.dataset.precedence,p),n=p)}n&&a.set(null,n)}i=t.instance,p=i.getAttribute("data-precedence"),u=a.get(p)||n,u===n&&a.set(null,i),a.set(p,i),this.count++,n=F0.bind(this),i.addEventListener("load",n),i.addEventListener("error",n),u?u.parentNode.insertBefore(i,u.nextSibling):(e=e.nodeType===9?e.head:e,e.insertBefore(i,e.firstChild)),t.state.loading|=4}}var Oc={$$typeof:k,Provider:null,Consumer:null,_currentValue:B,_currentValue2:B,_threadCount:0};function Kv(e,t,a,n,i,u,p,w,V){this.tag=1,this.containerInfo=e,this.pingCache=this.current=this.pendingChildren=null,this.timeoutHandle=-1,this.callbackNode=this.next=this.pendingContext=this.context=this.cancelPendingCommit=null,this.callbackPriority=0,this.expirationTimes=jr(-1),this.entangledLanes=this.shellSuspendCounter=this.errorRecoveryDisabledLanes=this.expiredLanes=this.warmLanes=this.pingedLanes=this.suspendedLanes=this.pendingLanes=0,this.entanglements=jr(0),this.hiddenUpdates=jr(null),this.identifierPrefix=n,this.onUncaughtError=i,this.onCaughtError=u,this.onRecoverableError=p,this.pooledCache=null,this.pooledCacheLanes=0,this.formState=V,this.incompleteTransitions=new Map}function t1(e,t,a,n,i,u,p,w,V,ce,Te,Re){return e=new Kv(e,t,a,p,V,ce,Te,Re,w),t=1,u===!0&&(t|=24),u=Sa(3,null,null,t),e.current=u,u.stateNode=e,t=fr(),t.refCount++,e.pooledCache=t,t.refCount++,u.memoizedState={element:n,isDehydrated:a,cache:t},O(u),e}function a1(e){return e?(e=wn,e):wn}function n1(e,t,a,n,i,u){i=a1(i),n.context===null?n.context=i:n.pendingContext=i,n=D(t),n.payload={element:a},u=u===void 0?null:u,u!==null&&(n.callback=u),a=H(e,n,t),a!==null&&(fn(a,e,t),Y(a,e,t))}function o1(e,t){if(e=e.memoizedState,e!==null&&e.dehydrated!==null){var a=e.retryLane;e.retryLane=a!==0&&a<t?a:t}}function Kf(e,t){o1(e,t),(e=e.alternate)&&o1(e,t)}function l1(e){if(e.tag===13||e.tag===31){var t=lo(e,67108864);t!==null&&fn(t,e,67108864),Kf(e,67108864)}}function s1(e){if(e.tag===13||e.tag===31){var t=Cn();t=Ks(t);var a=lo(e,t);a!==null&&fn(a,e,t),Kf(e,t)}}var V0=!0;function Pv(e,t,a,n){var i=U.T;U.T=null;var u=K.p;try{K.p=2,Pf(e,t,a,n)}finally{K.p=u,U.T=i}}function Yv(e,t,a,n){var i=U.T;U.T=null;var u=K.p;try{K.p=8,Pf(e,t,a,n)}finally{K.p=u,U.T=i}}function Pf(e,t,a,n){if(V0){var i=Yf(n);if(i===null)Nf(e,t,n,K0,a),r1(e,n);else if(Xv(i,e,t,a,n))n.stopPropagation();else if(r1(e,n),t&4&&-1<Wv.indexOf(e)){for(;i!==null;){var u=Co(i);if(u!==null)switch(u.tag){case 3:if(u=u.stateNode,u.current.memoizedState.isDehydrated){var p=So(u.pendingLanes);if(p!==0){var w=u;for(w.pendingLanes|=2,w.entangledLanes|=2;p;){var V=1<<31-da(p);w.entanglements[1]|=V,p&=~V}Io(u),(At&6)===0&&(_0=Et()+500,Ec(0))}}break;case 31:case 13:w=lo(u,2),w!==null&&fn(w,u,2),A0(),Kf(u,2)}if(u=Yf(n),u===null&&Nf(e,t,n,K0,a),u===i)break;i=u}i!==null&&n.stopPropagation()}else Nf(e,t,n,null,a)}}function Yf(e){return e=st(e),Wf(e)}var K0=null;function Wf(e){if(K0=null,e=To(e),e!==null){var t=f(e);if(t===null)e=null;else{var a=t.tag;if(a===13){if(e=h(t),e!==null)return e;e=null}else if(a===31){if(e=v(t),e!==null)return e;e=null}else if(a===3){if(t.stateNode.current.memoizedState.isDehydrated)return t.tag===3?t.stateNode.containerInfo:null;e=null}else t!==e&&(e=null)}}return K0=e,null}function i1(e){switch(e){case"beforetoggle":case"cancel":case"click":case"close":case"contextmenu":case"copy":case"cut":case"auxclick":case"dblclick":case"dragend":case"dragstart":case"drop":case"focusin":case"focusout":case"input":case"invalid":case"keydown":case"keypress":case"keyup":case"mousedown":case"mouseup":case"paste":case"pause":case"play":case"pointercancel":case"pointerdown":case"pointerup":case"ratechange":case"reset":case"resize":case"seeked":case"submit":case"toggle":case"touchcancel":case"touchend":case"touchstart":case"volumechange":case"change":case"selectionchange":case"textInput":case"compositionstart":case"compositionend":case"compositionupdate":case"beforeblur":case"afterblur":case"beforeinput":case"blur":case"fullscreenchange":case"focus":case"hashchange":case"popstate":case"select":case"selectstart":return 2;case"drag":case"dragenter":case"dragexit":case"dragleave":case"dragover":case"mousemove":case"mouseout":case"mouseover":case"pointermove":case"pointerout":case"pointerover":case"scroll":case"touchmove":case"wheel":case"mouseenter":case"mouseleave":case"pointerenter":case"pointerleave":return 8;case"message":switch(wo()){case ra:return 2;case Da:return 8;case Wa:case dn:return 32;case ka:return 268435456;default:return 32}default:return 32}}var Xf=!1,Ds=null,ks=null,Us=null,Bc=new Map,Hc=new Map,Os=[],Wv="mousedown mouseup touchcancel touchend touchstart auxclick dblclick pointercancel pointerdown pointerup dragend dragstart drop compositionend compositionstart keydown keypress keyup input textInput copy cut paste click change contextmenu reset".split(" ");function r1(e,t){switch(e){case"focusin":case"focusout":Ds=null;break;case"dragenter":case"dragleave":ks=null;break;case"mouseover":case"mouseout":Us=null;break;case"pointerover":case"pointerout":Bc.delete(t.pointerId);break;case"gotpointercapture":case"lostpointercapture":Hc.delete(t.pointerId)}}function Lc(e,t,a,n,i,u){return e===null||e.nativeEvent!==u?(e={blockedOn:t,domEventName:a,eventSystemFlags:n,nativeEvent:u,targetContainers:[i]},t!==null&&(t=Co(t),t!==null&&l1(t)),e):(e.eventSystemFlags|=n,t=e.targetContainers,i!==null&&t.indexOf(i)===-1&&t.push(i),e)}function Xv(e,t,a,n,i){switch(t){case"focusin":return Ds=Lc(Ds,e,t,a,n,i),!0;case"dragenter":return ks=Lc(ks,e,t,a,n,i),!0;case"mouseover":return Us=Lc(Us,e,t,a,n,i),!0;case"pointerover":var u=i.pointerId;return Bc.set(u,Lc(Bc.get(u)||null,e,t,a,n,i)),!0;case"gotpointercapture":return u=i.pointerId,Hc.set(u,Lc(Hc.get(u)||null,e,t,a,n,i)),!0}return!1}function c1(e){var t=To(e.target);if(t!==null){var a=f(t);if(a!==null){if(t=a.tag,t===13){if(t=h(a),t!==null){e.blockedOn=t,Gr(e.priority,function(){s1(a)});return}}else if(t===31){if(t=v(a),t!==null){e.blockedOn=t,Gr(e.priority,function(){s1(a)});return}}else if(t===3&&a.stateNode.current.memoizedState.isDehydrated){e.blockedOn=a.tag===3?a.stateNode.containerInfo:null;return}}}e.blockedOn=null}function P0(e){if(e.blockedOn!==null)return!1;for(var t=e.targetContainers;0<t.length;){var a=Yf(e.nativeEvent);if(a===null){a=e.nativeEvent;var n=new a.constructor(a.type,a);lt=n,a.target.dispatchEvent(n),lt=null}else return t=Co(a),t!==null&&l1(t),e.blockedOn=a,!1;t.shift()}return!0}function u1(e,t,a){P0(e)&&a.delete(t)}function Zv(){Xf=!1,Ds!==null&&P0(Ds)&&(Ds=null),ks!==null&&P0(ks)&&(ks=null),Us!==null&&P0(Us)&&(Us=null),Bc.forEach(u1),Hc.forEach(u1)}function Y0(e,t){e.blockedOn===t&&(e.blockedOn=null,Xf||(Xf=!0,o.unstable_scheduleCallback(o.unstable_NormalPriority,Zv)))}var W0=null;function f1(e){W0!==e&&(W0=e,o.unstable_scheduleCallback(o.unstable_NormalPriority,function(){W0===e&&(W0=null);for(var t=0;t<e.length;t+=3){var a=e[t],n=e[t+1],i=e[t+2];if(typeof n!="function"){if(Wf(n||a)===null)continue;break}var u=Co(a);u!==null&&(e.splice(t,3),t-=3,Pu(u,{pending:!0,data:i,method:a.method,action:n},n,i))}}))}function Dr(e){function t(V){return Y0(V,e)}Ds!==null&&Y0(Ds,e),ks!==null&&Y0(ks,e),Us!==null&&Y0(Us,e),Bc.forEach(t),Hc.forEach(t);for(var a=0;a<Os.length;a++){var n=Os[a];n.blockedOn===e&&(n.blockedOn=null)}for(;0<Os.length&&(a=Os[0],a.blockedOn===null);)c1(a),a.blockedOn===null&&Os.shift();if(a=(e.ownerDocument||e).$$reactFormReplay,a!=null)for(n=0;n<a.length;n+=3){var i=a[n],u=a[n+1],p=i[ga]||null;if(typeof u=="function")p||f1(a);else if(p){var w=null;if(u&&u.hasAttribute("formAction")){if(i=u,p=u[ga]||null)w=p.formAction;else if(Wf(i)!==null)continue}else w=p.action;typeof w=="function"?a[n+1]=w:(a.splice(n,3),n-=3),f1(a)}}}function h1(){function e(u){u.canIntercept&&u.info==="react-transition"&&u.intercept({handler:function(){return new Promise(function(p){return i=p})},focusReset:"manual",scroll:"manual"})}function t(){i!==null&&(i(),i=null),n||setTimeout(a,20)}function a(){if(!n&&!navigation.transition){var u=navigation.currentEntry;u&&u.url!=null&&navigation.navigate(u.url,{state:u.getState(),info:"react-transition",history:"replace"})}}if(typeof navigation=="object"){var n=!1,i=null;return navigation.addEventListener("navigate",e),navigation.addEventListener("navigatesuccess",t),navigation.addEventListener("navigateerror",t),setTimeout(a,100),function(){n=!0,navigation.removeEventListener("navigate",e),navigation.removeEventListener("navigatesuccess",t),navigation.removeEventListener("navigateerror",t),i!==null&&(i(),i=null)}}}function Zf(e){this._internalRoot=e}X0.prototype.render=Zf.prototype.render=function(e){var t=this._internalRoot;if(t===null)throw Error(c(409));var a=t.current,n=Cn();n1(a,n,e,t,null,null)},X0.prototype.unmount=Zf.prototype.unmount=function(){var e=this._internalRoot;if(e!==null){this._internalRoot=null;var t=e.containerInfo;n1(e.current,2,null,e,null,null),A0(),t[$n]=null}};function X0(e){this._internalRoot=e}X0.prototype.unstable_scheduleHydration=function(e){if(e){var t=qr();e={blockedOn:null,target:e,priority:t};for(var a=0;a<Os.length&&t!==0&&t<Os[a].priority;a++);Os.splice(a,0,e),a===0&&c1(e)}};var d1=l.version;if(d1!=="19.2.8")throw Error(c(527,d1,"19.2.8"));K.findDOMNode=function(e){var t=e._reactInternals;if(t===void 0)throw typeof e.render=="function"?Error(c(188)):(e=Object.keys(e).join(","),Error(c(268,e)));return e=d(t),e=e!==null?x(e):null,e=e===null?null:e.stateNode,e};var Qv={bundleType:0,version:"19.2.8",rendererPackageName:"react-dom",currentDispatcherRef:U,reconcilerVersion:"19.2.8"};if(typeof __REACT_DEVTOOLS_GLOBAL_HOOK__<"u"){var Z0=__REACT_DEVTOOLS_GLOBAL_HOOK__;if(!Z0.isDisabled&&Z0.supportsFiber)try{pn=Z0.inject(Qv),oa=Z0}catch{}}return qc.createRoot=function(e,t){if(!s(e))throw Error(c(299));var a=!1,n="",i=wd,u=bd,p=Md;return t!=null&&(t.unstable_strictMode===!0&&(a=!0),t.identifierPrefix!==void 0&&(n=t.identifierPrefix),t.onUncaughtError!==void 0&&(i=t.onUncaughtError),t.onCaughtError!==void 0&&(u=t.onCaughtError),t.onRecoverableError!==void 0&&(p=t.onRecoverableError)),t=t1(e,1,!1,null,null,a,n,null,i,u,p,h1),e[$n]=t.current,Rf(e),new Zf(t)},qc.hydrateRoot=function(e,t,a){if(!s(e))throw Error(c(299));var n=!1,i="",u=wd,p=bd,w=Md,V=null;return a!=null&&(a.unstable_strictMode===!0&&(n=!0),a.identifierPrefix!==void 0&&(i=a.identifierPrefix),a.onUncaughtError!==void 0&&(u=a.onUncaughtError),a.onCaughtError!==void 0&&(p=a.onCaughtError),a.onRecoverableError!==void 0&&(w=a.onRecoverableError),a.formState!==void 0&&(V=a.formState)),t=t1(e,1,!0,t,a??null,n,i,V,u,p,w,h1),t.context=a1(null),a=t.current,n=Cn(),n=Ks(n),i=D(n),i.callback=null,H(a,i,n),a=n,t.current.lanes=a,Vs(t,a),Io(t),e[$n]=t.current,Rf(e),new X0(t)},qc.version="19.2.8",qc}var N1;function Wg(){if(N1)return Jf.exports;N1=1;function o(){if(!(typeof __REACT_DEVTOOLS_GLOBAL_HOOK__>"u"||typeof __REACT_DEVTOOLS_GLOBAL_HOOK__.checkDCE!="function"))try{__REACT_DEVTOOLS_GLOBAL_HOOK__.checkDCE(o)}catch(l){console.error(l)}}return o(),Jf.exports=Yg(),Jf.exports}var Xg=Wg();const Zg="modulepreload",Qg=function(o,l){return new URL(o,l).href},D1={},Jn=function(l,r,c){let s=Promise.resolve();if(r&&r.length>0){let h=function(x){return Promise.all(x.map(b=>Promise.resolve(b).then(T=>({status:"fulfilled",value:T}),T=>({status:"rejected",reason:T}))))};const v=document.getElementsByTagName("link"),m=document.querySelector("meta[property=csp-nonce]"),d=m?.nonce||m?.getAttribute("nonce");s=h(r.map(x=>{if(x=Qg(x,c),x in D1)return;D1[x]=!0;const b=x.endsWith(".css"),T=b?'[rel="stylesheet"]':"";if(!!c)for(let L=v.length-1;L>=0;L--){const S=v[L];if(S.href===x&&(!b||S.rel==="stylesheet"))return}else if(document.querySelector(`link[href="${x}"]${T}`))return;const R=document.createElement("link");if(R.rel=b?"stylesheet":Zg,b||(R.as="script"),R.crossOrigin="",R.href=x,d&&R.setAttribute("nonce",d),document.head.appendChild(R),b)return new Promise((L,S)=>{R.addEventListener("load",L),R.addEventListener("error",()=>S(new Error(`Unable to preload CSS for ${x}`)))})}))}function f(h){const v=new Event("vite:preloadError",{cancelable:!0});if(v.payload=h,window.dispatchEvent(v),!v.defaultPrevented)throw h}return s.then(h=>{for(const v of h||[])v.status==="rejected"&&f(v.reason);return l().catch(f)})},ns=()=>typeof window<"u"&&"__TAURI_INTERNALS__"in window;async function Bi(o,l){if(ns()){const{invoke:c}=await Jn(async()=>{const{invoke:s}=await Promise.resolve().then(()=>Dx);return{invoke:s}},void 0,import.meta.url);return c(o,l)}const{webInvoke:r}=await Jn(async()=>{const{webInvoke:c}=await import("./webBackend-sNFyw_1v.js");return{webInvoke:c}},[],import.meta.url);return r(o,l)}const Ig=Object.freeze(Object.defineProperty({__proto__:null,invoke:Bi,isDesktop:ns},Symbol.toStringTag,{value:"Module"}));async function mp(o,l){if(ns()){const{listen:c}=await Jn(async()=>{const{listen:s}=await import("./event-5A2Zquv0.js");return{listen:s}},__vite__mapDeps([0,1]),import.meta.url);return c(o,l)}const{onProgress:r}=await Jn(async()=>{const{onProgress:c}=await import("./webBackend-sNFyw_1v.js");return{onProgress:c}},[],import.meta.url);return r(c=>l({payload:c}))}async function bh(o){if(ns()){const{save:l}=await Jn(async()=>{const{save:r}=await import("./index-CkcAa4G7.js");return{save:r}},__vite__mapDeps([2,1]),import.meta.url);return l(o)}return o.defaultPath??"download"}const pp=new Map;async function vp(o){if(ns()){const{open:l}=await Jn(async()=>{const{open:c}=await import("./index-CkcAa4G7.js");return{open:c}},__vite__mapDeps([2,1]),import.meta.url),r=await l(o);return Array.isArray(r)?r[0]??null:r}return new Promise(l=>{const r=document.createElement("input");r.type="file";const c=o.filters?.flatMap(s=>s.extensions.map(f=>`.${f}`))??[];c.length&&(r.accept=c.join(",")),r.onchange=()=>{const s=r.files?.[0];if(!s)return l(null);const f=`browser-file:${s.name}`;pp.set(f,s),l(f)},r.oncancel=()=>l(null),r.click()})}const ea=(()=>{try{const o=new URLSearchParams(window.location.search).get("mobile");if(o==="0")return!1;if(o==="1")return!0;const l=navigator.userAgent;return/iPhone|iPad|iPod|Android/i.test(l)||/Macintosh/.test(l)&&navigator.maxTouchPoints>1}catch{return!1}})(),uu="该设备内存有限，已使用轻量模式",Wc="terrainLab.mounting",ah="terrainLab.safeMode",kh=()=>{try{return window.localStorage}catch{return null}},gp=(()=>{try{const o=kh(),l=new URLSearchParams(window.location.search).get("safe");return l==="0"?(o?.removeItem(ah),o?.removeItem(Wc),!1):l==="1"?!0:!ea||!o?!1:(o.getItem(Wc)&&(o.removeItem(Wc),o.setItem(ah,"1")),o.getItem(ah)==="1")}catch{return!1}})(),Ls=gp;function yp(){ea&&kh()?.setItem(Wc,String(Date.now()))}function Mh(){kh()?.removeItem(Wc)}const Jg=Object.freeze(Object.defineProperty({__proto__:null,LIGHT_MODE_NOTICE:uu,crashedLastTime:gp,isConstrainedDevice:ea,isSafeMode:Ls,listen:mp,markMountFinished:Mh,markMountStarted:yp,open:vp,pickedFiles:pp,save:bh},Symbol.toStringTag,{value:"Module"}));let nh=[];async function $g(o){const l=await Bi("generate_terrain",{config:o});return ea&&await e2(l),l}async function e2(o){for(const r of nh)URL.revokeObjectURL(r);nh=[];const l=o.analysisPreviews;for(const r of Object.keys(l)){const c=l[r];if(!(typeof c!="string"||!c.startsWith("data:")))try{const s=await(await fetch(c)).blob(),f=URL.createObjectURL(s);nh.push(f),l[r]=f}catch{}}}const oh=new Map;async function t2(o,l,r){const{decodeCityBinary:c}=await Jn(async()=>{const{decodeCityBinary:m}=await Promise.resolve().then(()=>r2);return{decodeCityBinary:m}},void 0,import.meta.url),s=async m=>{try{const d=await Bi("city_tile_bin",{index:o,column:l,row:r,withTextures:m});return c(d instanceof ArrayBuffer?d:new Uint8Array(d).buffer)}catch(d){const x=await fetch(`/city-tiles/${o}-${l}-${r}.json`);if(!x.ok)throw d;const[b]=await x.json();return b}},f=oh.get(o);if(f){const m=await f,d=await s(!1),x=new Set(d.textures.map(b=>b.name));return d.textures=[...m.filter(b=>!x.has(b.name)),...d.textures],d}const h=(async()=>await s(!0))(),v=h.then(m=>m.textures.filter(d=>d.name!=="cnfacade/table"&&typeof d.data!="string").map(d=>({...d,data:d.data.slice()})));return oh.set(o,v),v.catch(()=>oh.delete(o)),h}async function a2(o){return Bi("city_scene",{index:o})}async function n2(o,l,r){if(!ns()){const{exportPng:c}=await Jn(async()=>{const{exportPng:s}=await import("./webBackend-sNFyw_1v.js");return{exportPng:s}},[],import.meta.url);return c(o,l,r)}return Bi("export_terrain",{config:o,outputPath:l,outputSize:r})}async function o2(o,l){if(!ns()){const{projectToFile:r}=await Jn(async()=>{const{projectToFile:c}=await import("./webBackend-sNFyw_1v.js");return{projectToFile:c}},[],import.meta.url);return r(o,l)}return Bi("save_project",{project:o,outputPath:l})}async function l2(o){if(!ns()){const{pickedFiles:l}=await Jn(async()=>{const{pickedFiles:s}=await Promise.resolve().then(()=>Jg);return{pickedFiles:s}},void 0,import.meta.url),r=l.get(o);if(!r)throw new Error("the chosen project file is no longer available");const{projectFromBytes:c}=await Jn(async()=>{const{projectFromBytes:s}=await import("./webBackend-sNFyw_1v.js");return{projectFromBytes:s}},[],import.meta.url);return c(new Uint8Array(await r.arrayBuffer()))}return Bi("load_project",{inputPath:o})}const Hr=(()=>{try{return typeof window<"u"&&new URLSearchParams(window.location.search).get("perf")==="1"}catch{return!1}})(),Vt={frames:0,frameMs:0,worstFrameMs:0,renderCpuMs:0,drawCalls:0,triangles:0,geometries:0,textures:0,timings:{}};Hr&&typeof window<"u"&&(window.__PERF__=Vt);function Ka(o,l){Hr&&(o.endsWith("MaxMs")?Vt.timings[o]=Math.max(Vt.timings[o]??0,l):Vt.timings[o]=l)}function s2(o,l){if(!Hr)return l();const r=performance.now();try{return l()}finally{Ka(o,performance.now()-r)}}function i2(o){if(!Hr)return{begin(){},end(){},dispose(){}};o.info.autoReset=!1;const l=document.createElement("div");l.style.cssText="position:fixed;left:8px;top:8px;z-index:99999;padding:4px 8px;background:rgba(0,0,0,.65);color:#9f9;font:11px/1.35 ui-monospace,monospace;white-space:pre;pointer-events:none;border-radius:4px",document.body.appendChild(l);let r=0,c=0;return{begin(){o.info.reset(),c=performance.now()},end(){const s=performance.now(),f=s-c;if(Vt.renderCpuMs=Vt.renderCpuMs===0?f:Vt.renderCpuMs*.9+f*.1,r>0){const h=s-r;Vt.frameMs=Vt.frameMs===0?h:Vt.frameMs*.9+h*.1,Vt.worstFrameMs=Math.max(Vt.worstFrameMs*.995,h)}if(r=s,Vt.frames+=1,Vt.drawCalls=o.info.render.calls,Vt.triangles=o.info.render.triangles,Vt.geometries=o.info.memory.geometries,Vt.textures=o.info.memory.textures,Vt.frames%15===0){const h=Vt.timings;l.textContent=`frame ${Vt.frameMs.toFixed(1)} ms (worst ${Vt.worstFrameMs.toFixed(0)})  render ${Vt.renderCpuMs.toFixed(1)}
draws ${Vt.drawCalls}  tris ${(Vt.triangles/1e3).toFixed(0)}k  geo ${Vt.geometries}  tex ${Vt.textures}
`+Object.entries(h).map(([v,m])=>`${v} ${m.toFixed(0)}`).join("  ")}},dispose(){l.remove()}}}function xp(o){const l=new DataView(o,0,8),r=String.fromCharCode(l.getUint8(0),l.getUint8(1),l.getUint8(2),l.getUint8(3));if(r!=="CSB1")throw new Error(`not a city scene container (magic ${JSON.stringify(r)})`);const c=l.getUint32(4,!0),s=JSON.parse(new TextDecoder().decode(new Uint8Array(o,8,c))),f=Math.ceil((8+c)/4)*4,h=([d,x])=>new Float32Array(o,f+d,x/4),v=([d,x])=>new Uint32Array(o,f+d,x/4),m=([d,x])=>new Uint8Array(o,f+d,x);return{...s,meshes:s.meshes.map(d=>({...d,positions:h(d.positions),normals:m(d.normals),colors:d.colors?m(d.colors):void 0,uvs:d.uvs?h(d.uvs):void 0,indices:v(d.indices)})),instances:s.instances.map(d=>({...d,data:h(d.data)})),textures:s.textures.map(d=>({...d,data:m(d.data)}))}}async function wp(o){const{invoke:l}=await Jn(async()=>{const{invoke:f}=await Promise.resolve().then(()=>Ig);return{invoke:f}},void 0,import.meta.url),r=performance.now(),c=await l("city_scene_bin",{index:o});Ka("cityFetchMs",performance.now()-r);const s=c instanceof ArrayBuffer?c:new Uint8Array(c).buffer;return s2("cityDecodeMs",()=>xp(s))}const r2=Object.freeze(Object.defineProperty({__proto__:null,decodeCityBinary:xp,loadCityScene:wp},Symbol.toStringTag,{value:"Module"})),bp={tileLoadM:600,maxTiles:9,anisotropy:16,lodScale:1,grassShells:!0,treeLodM:[22,45,160],treeFarM:1500,tileBudgetMs:6},c2={...bp,tileBudgetMs:3},as=ea?c2:bp,Ya={treeDetail:450,treeCoreNear:150,treeCoreFar:500,hedge:350,tuft:180,tallProp:380,lowProp:160,fineStatic:700,flatStatic:1500,moveEpsilon:2.5,turnCosine:.9997,frustumMarginM:90,shadowTrees:700,shadowAll:2200},es=(()=>{const o=as.lodScale;return{treeDetail:Ya.treeDetail*o,treeCoreNear:Ya.treeCoreNear*o,treeCoreFar:Ya.treeCoreFar*o,hedge:Ya.hedge*o,tuft:Ya.tuft*o,tallProp:Ya.tallProp*o,lowProp:Ya.lowProp*o,fineStatic:Ya.fineStatic*o,flatStatic:Ya.flatStatic*o}})(),u2=/^(trim\.|wire|sign\/|signal\.|awning|balcony)/,f2=/^(kerb|marking\.|barrier|median)/,Mp=45;function h2(o){return o.key.startsWith("car/far.")?Mp:0}function d2(o){const{key:l,part:r}=o;return l.startsWith("car/")?l.startsWith("car/far.")?Number.POSITIVE_INFINITY:Mp:l.startsWith("tree/")?Number.POSITIVE_INFINITY:l==="hedge"?es.hedge:l==="tuft"?es.tuft:l.startsWith("furniture/")?/lamp|pole|gantry|sign\.guide|shelter/.test(l)?es.tallProp:es.lowProp:Number.POSITIVE_INFINITY}function m2(o){return u2.test(o)?es.fineStatic:f2.test(o)?es.flatStatic:Number.POSITIVE_INFINITY}class p2{constructor(l){this.handles=l;for(const r of l.statics){const c=r.geometry.boundingBox??new Eh().setFromObject(r);this.statics.push({object:r,box:c,radius:m2(r.name),cast:r.castShadow})}this.sets=l.lodSets,this.setRadius=this.sets.map(d2),this.setMinimum=this.sets.map(h2);for(const r of this.sets)r.mesh.userData.cast=r.mesh.castShadow}statics=[];sets;setRadius;setMinimum;lastCamera=new ot(Number.NaN,0,0);lastForward=new ot(0,0,-1);frustum=null;shadowTier=-1;keptInstances=0;hiddenStatics=0;update(l,r,c,s){const f=s<Ya.shadowTrees?0:s<Ya.shadowAll?1:2;let h=!1;if(f!==this.shadowTier){this.shadowTier=f,h=!0;for(const m of this.statics)m.object.castShadow=m.cast&&f<2;for(const m of this.sets)m.mesh.castShadow=!!m.mesh.userData.cast&&f<1}return!Number.isNaN(this.lastCamera.x)&&l.distanceToSquared(this.lastCamera)<=Ya.moveEpsilon*Ya.moveEpsilon&&r.dot(this.lastForward)>=Ya.turnCosine||(this.lastCamera.copy(l),this.lastForward.copy(r),this.frustum=c,this.rebuild(l)),h}rebuild(l){let r=0;for(const s of this.statics){const f=s.radius===Number.POSITIVE_INFINITY||s.box.distanceToPoint(l)<=s.radius;s.object.visible!==f&&(s.object.visible=f),f||(r+=1)}this.hiddenStatics=r;let c=0;for(let s=0;s<this.sets.length;s+=1){const f=this.sets[s],h=this.setRadius[s],v=this.setMinimum[s],m=f.key.startsWith("tree/"),d=f.key.startsWith("car/"),x=m&&f.part==="mass",b=f.mesh,T=b.instanceMatrix.array,A=b.instanceColor?b.instanceColor.array:null,R=f.far,L=R?R.instanceMatrix.array:null,S=R&&R.instanceColor?R.instanceColor.array:null,j=f.bounds,P=this.frustum?this.frustum.planes:null,k=Ya.frustumMarginM,_=f.matrices,$=f.colors;let Z=0,le=0;for(let W=0;W<f.count;W+=1){const J=W*4,ye=W*16+12,Me=(d?_[ye]:j[J])-l.x,G=(d?_[ye+1]:j[J+1])-l.y,N=(d?_[ye+2]:j[J+2])-l.z,se=Math.sqrt(Me*Me+G*G+N*N)-(d?0:j[J+3]);if(P){let K=!1;for(let B=0;B<6;B+=1){const ee=P[B],be=ee.normal;if(be.x*j[J]+be.y*j[J+1]+be.z*j[J+2]+ee.constant+k+j[J+3]<0){K=!0;break}}if(K)continue}let ne=!1;if(m){if(x){if(se<es.treeCoreNear)continue;ne=se>=es.treeCoreFar}else if(se>=es.treeDetail)continue}else if(se>=h||se<v)continue;const U=W*16;if(ne&&L){const K=le*16;for(let B=0;B<16;B+=1)L[K+B]=_[U+B];S&&$&&(S[le*3]=$[W*3],S[le*3+1]=$[W*3+1],S[le*3+2]=$[W*3+2]),le+=1}else{const K=Z*16;for(let B=0;B<16;B+=1)T[K+B]=_[U+B];A&&$&&(A[Z*3]=$[W*3],A[Z*3+1]=$[W*3+1],A[Z*3+2]=$[W*3+2]),Z+=1}}this.commit(b,Z,A!==null),R&&this.commit(R,le,S!==null),c+=Z+le}this.keptInstances=c}commit(l,r,c){l.count=r,l.visible=r>0,r!==0&&(l.instanceMatrix.clearUpdateRanges(),l.instanceMatrix.addUpdateRange(0,r*16),l.instanceMatrix.needsUpdate=!0,c&&l.instanceColor&&(l.instanceColor.clearUpdateRanges(),l.instanceColor.addUpdateRange(0,r*3),l.instanceColor.needsUpdate=!0),l.computeBoundingSphere())}}const Sp=`
varying vec3 vFurRel;
// Cell hashes are taken on wrapped coordinates: a lawn is thousands of metres from the
// origin and a hash of a million loses every bit it has. The noise is periodic over a
// few hundred cells, which nobody can see.
float furHash(vec2 p) {
  p = mod(p, vec2(251.0, 241.0));
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
float furNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(furHash(i), furHash(i + vec2(1, 0)), f.x), mix(furHash(i + vec2(0, 1)), furHash(i + vec2(1, 1)), f.x), f.y);
}
`,v2=`
${Sp}
uniform vec3 uFurTip;
uniform vec3 uFurDry;
`,g2=`
{
  vec2 p = (vFurRel + cameraPosition).xz;
  // How big one pixel is on the ground, metres: detail below it must not be drawn.
  // The footprint of one pixel on the ground, metres. At a grazing angle it is long
  // one way and short the other; a layer must be gone when its feature is smaller
  // than the *long* side, or it smears into streaks along the view direction.
  vec2 fdx = dFdx(p);
  vec2 fdy = dFdy(p);
  float px = max(length(fdx), length(fdy));
  float blade = furNoise(p * 70.0);
  float blade2 = furNoise(p * 31.0 + 17.0);
  float clump = furNoise(p * 9.0 + 3.0);
  float lushNoise = furNoise(p * 0.55 + 11.0);
  float macro = furNoise(p * 0.07 + 5.0);
  float fBlade = 1.0 - smoothstep(0.003, 0.014, px);
  float fClump = 1.0 - smoothstep(0.02, 0.10, px);
  float fPatch = 1.0 - smoothstep(0.25, 1.0, px);
  float fMacro = 1.0 - smoothstep(3.0, 10.0, px);
  float fine = mix(0.5, 0.5 * (blade + blade2), fBlade);
  float lum = 0.62 + 0.76 * fine;
  lum *= mix(1.0, 0.78 + 0.44 * clump, fClump);
  lum *= mix(1.0, 0.86 + 0.28 * lushNoise, fPatch);
  // Lush to dry across the lawn, a metres-wide drift.
  vec3 col = diffuseColor.rgb * lum;
  col = mix(col, col * uFurDry, smoothstep(0.35, 0.8, macro) * 0.55 * fMacro);
  // Sun-bleached tips where the blade is tall.
  col = mix(col, col * uFurTip, smoothstep(0.55, 1.0, fine) * 0.5);
  // Worn and thin ground in broad drifts that survive distance: a lawn that is
  // one green from kerb to kerb is a carpet. And turf is a dull, dark green.
  float worn = furNoise(p * 0.19 + 23.0) * 0.65 + furNoise(p * 0.043 + 7.0) * 0.35;
  col = mix(col, col * vec3(1.12, 0.98, 0.74), smoothstep(0.45, 0.75, worn) * 0.5);
  col *= 0.82 + 0.30 * furNoise(p * 0.11 + 51.0);
  col = mix(vec3(dot(col, vec3(0.30, 0.59, 0.11))), col, 0.82) * 0.86;
  diffuseColor.rgb = col;
}
`,y2=`
{
  vec2 p = (vFurRel + cameraPosition).xz;
  float px = max(length(dFdx(p)), length(dFdy(p)));
  float fc = 1.0 - smoothstep(0.02, 0.10, px);
  float e = 0.12;
  float c0 = furNoise(p * 9.0 + 3.0);
  vec2 g = vec2(furNoise(p * 9.0 + 3.0 + vec2(e, 0.0)) - c0, furNoise(p * 9.0 + 3.0 + vec2(0.0, e)) - c0) / e;
  vec3 tilt = vec3(-g.x, 0.0, -g.y) * 0.16 * fc;
  normal = normalize(normal + normalize(mat3(viewMatrix) * tilt + 1e-5) * length(tilt));
}
`,x2=`
#if NUM_DIR_LIGHTS > 0
{
  vec3 L = directionalLights[0].direction;
  vec3 V = normalize(vViewPosition);
  float ndv = clamp(dot(normalize(vNormal), V), 0.0, 1.0);
  // A pile of thin blades is lighter across the grain...
  float rim = pow(1.0 - ndv, 3.0);
  // ...and glows when the sun is behind it.
  float back = pow(max(dot(-V, L), 0.0), 3.0) * 0.5 + 0.25;
  // The pile's glow is sunlight: none of it in shadow, and diffuse (1/pi).
  // Unshadowed and without that factor a lawn in shade was as bright as one in sun.
  float sunShade = 1.0;
  #if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
    if ( receiveShadow ) sunShade = getShadow( directionalShadowMap[ 0 ], directionalLightShadows[ 0 ].shadowMapSize, directionalLightShadows[ 0 ].shadowIntensity, directionalLightShadows[ 0 ].shadowBias, directionalLightShadows[ 0 ].shadowRadius, vDirectionalShadowCoord[ 0 ] );
  #endif
  vec3 pile = diffuseColor.rgb * directionalLights[0].color * RECIPROCAL_PI * sunShade;
  totalEmissiveRadiance += pile * (rim * 1.2 * back + 0.10);
}
#endif
`;function w2(o){return o.replace("#include <common>",`#include <common>
varying vec3 vFurRel;`).replace("#include <project_vertex>",`#include <project_vertex>
#ifdef USE_INSTANCING
  vFurRel = (modelMatrix * instanceMatrix * vec4(transformed, 1.0)).xyz - cameraPosition;
#else
  vFurRel = (modelMatrix * vec4(transformed, 1.0)).xyz - cameraPosition;
#endif`)}function b2(o,l=14208906,r=12037482){const c=o.onBeforeCompile,s=o.customProgramCacheKey?.bind(o);o.customProgramCacheKey=()=>`${s?s():""}|fur`;const f=new Lt(l),h=new Lt(r);return f.multiplyScalar(1/.85),h.multiplyScalar(1/.72),o.onBeforeCompile=(v,m)=>{c?.(v,m),v.uniforms.uFurTip={value:f},v.uniforms.uFurDry={value:h},v.vertexShader=w2(v.vertexShader),v.fragmentShader=v.fragmentShader.replace("void main() {",`${v2}
void main() {`).replace("#include <color_fragment>",`#include <color_fragment>
${g2}`).replace("#include <normal_fragment_maps>",`#include <normal_fragment_maps>
${y2}`).replace("#include <emissivemap_fragment>",`#include <emissivemap_fragment>
${x2}`)},o.roughness=1,o.needsUpdate=!0,o}const Kc=16,M2=.11;function S2(o){const l=new Xe({color:7044167,roughness:1,metalness:0});return l.customProgramCacheKey=()=>"grass-shell",l.onBeforeCompile=r=>{r.uniforms.uShells={value:Kc},r.uniforms.uShellHeight={value:M2},r.vertexShader=r.vertexShader.replace("#include <common>",`#include <common>
varying vec3 vFurRel;
varying float vShell;
uniform float uShells;
uniform float uShellHeight;`).replace("#include <begin_vertex>",`#include <begin_vertex>
float shell = float(gl_InstanceID + 1) / uShells;
vShell = shell;
transformed += normalize(normal) * (uShellHeight * shell);`).replace("#include <project_vertex>",`#include <project_vertex>
vFurRel = (modelMatrix * vec4(transformed, 1.0)).xyz - cameraPosition;`),r.fragmentShader=r.fragmentShader.replace("void main() {",`${Sp}
varying float vShell;
void main() {
  {
    vec2 p = (vFurRel + cameraPosition).xz;
    float px = max(length(dFdx(p)), length(dFdy(p)));
    // Blades a centimetre across, one per cell; the cell's own height decides how
    // many shells it reaches, and its width tapers toward the tip.
    float density = 90.0;
    vec2 cell = floor(p * density);
    vec2 local = fract(p * density) - 0.5;
    float h = 0.35 + 0.65 * furHash(cell);
    vec2 offset = (vec2(furHash(cell + 7.0), furHash(cell + 13.0)) - 0.5) * 0.45;
    float r = length(local - offset);
    float width = 0.46 * (1.0 - vShell / max(h, 0.05));
    // Fade to nothing as blades get thinner than a pixel: the base lawn takes over.
    float far = smoothstep(0.012, 0.05, px);
    // The blades thin out with distance and are gone at the edge of the carpet, so the
    // pile melts into the lawn the surface shader draws beyond it.
    float edge = smoothstep(14.0, 34.0, length(vFurRel.xz));
    if (vShell > h * (1.0 - edge) || r > width || far > 0.97) discard;
  }`).replace("#include <color_fragment>",`#include <color_fragment>
{
  float h = 0.35 + 0.65 * furHash(floor((vFurRel + cameraPosition).xz * 90.0));
  float t = vShell / max(h, 0.05);
  // Dark and damp at the root, bleached at the tip, one blade to the next.
  float tone = 0.55 + 0.9 * furHash(floor((vFurRel + cameraPosition).xz * 90.0) + 3.0);
  diffuseColor.rgb *= mix(0.62, 1.25, vShell) * (0.72 + 0.4 * tone);
  diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * vec3(1.25, 1.18, 0.75), t * 0.45);
}`)},l}class T2{constructor(l,r,c=36){this.reachM=c,this.material=S2();for(const s of l){const f=s.geometry.boundingBox??(s.geometry.computeBoundingBox(),s.geometry.boundingBox);this.tracked.push({object:s,box:f,shells:null})}}tracked=[];material;identity=new In;carpetMesh=null;carpet(l,r,c=40){const s=new Vc(c*2,c*2,1,1);s.rotateX(-Math.PI/2);const f=new Pa(s,this.material,Kc);for(let h=0;h<Kc;h+=1)f.setMatrixAt(h,this.identity);f.instanceMatrix.needsUpdate=!0,f.position.y=l,f.castShadow=!1,f.receiveShadow=!0,f.frustumCulled=!1,r.add(f),this.carpetMesh=f}update(l){this.carpetMesh&&(this.carpetMesh.position.x=Math.round(l.x),this.carpetMesh.position.z=Math.round(l.z));for(const r of this.tracked){const c=r.object.visible&&r.box.distanceToPoint(l)<this.reachM;if(c&&!r.shells){const s=new Pa(r.object.geometry,this.material,Kc);for(let f=0;f<Kc;f+=1)s.setMatrixAt(f,this.identity);s.instanceMatrix.needsUpdate=!0,s.castShadow=!1,s.receiveShadow=!0,s.frustumCulled=!1,s.position.copy(r.object.position),s.quaternion.copy(r.object.quaternion),s.scale.copy(r.object.scale),r.object.parent?.add(s),r.shells=s}r.shells&&(r.shells.visible=c)}}dispose(){this.carpetMesh&&(this.carpetMesh.removeFromParent(),this.carpetMesh.geometry.dispose(),this.carpetMesh.dispose());for(const l of this.tracked)l.shells&&(l.shells.removeFromParent(),l.shells.dispose());this.material.dispose()}}const C2=32;class Uh{exports;speciesKeys;constructor(l){this.exports=l;const r=[],c=new TextDecoder;for(let s=0;s<l.tree_species_count();s+=1){const f=l.tree_species_key(s);r.push(c.decode(new Uint8Array(l.memory.buffer,l.tree_buffer_ptr(),f)))}this.speciesKeys=r}static async load(l="./worldgen_trees.wasm"){const r=await fetch(l);if(!r.ok)throw new Error(`${l}: ${r.status} ${r.statusText}`);const c=await r.arrayBuffer(),{instance:s}=await WebAssembly.instantiate(c,{});return new Uh(s.exports)}speciesIndex(l){return this.speciesKeys.indexOf(l)}grow(l,r){const c=Math.floor(l.seed),s=this.exports.tree_generate(l.species,c>>>0,Math.floor(c/4294967296)>>>0,l.height,l.openness??.7,l.age??.7,l.season??.5,l.health??1,l.lift??0,r),f=new Uint8Array(this.exports.memory.buffer,this.exports.tree_buffer_ptr(),s).slice().buffer,h=new DataView(f),v=k=>h.getUint32(k*4,!0),m=k=>h.getFloat32(k*4,!0);if(v(0)!==1162170964)throw new Error("not a tree buffer");const d=v(2),x=v(3),b=k=>[m(k),m(k+1),m(k+2)];let T=C2*4;const A=new Float32Array(f,T,d*8);T+=d*32;const R=new Float32Array(f,T,x*4);T+=x*16;const L=new Int8Array(f,T,x*4);T+=x*4;const S=new Int8Array(f,T,x*4);T+=x*4;const j=new Uint8Array(f,T,x*4);T+=x*4;const P=new Uint8Array(f,T,x*4);return{species:v(15),leafForm:v(16),lod:v(28),height:m(4),crownRadius:m(5),crownBase:m(6),trunkRadius:m(7),bark:b(8),cover:m(11),autumn:m(12),flush:m(13),bloom:m(14),foliage:b(17),autumnColour:b(20),bloomColour:b(23),leafAspect:m(26),fissure:m(27),segments:A,segmentCount:d,leafPlacement:R,leafDirection:L,leafNormal:S,leafShape:j,leafTint:P,leafCount:x}}}const _2=16;class Oh{workers=[];busy=[];waiting=new Map;next=1;static create(l=Math.max(1,Math.min(3,(navigator.hardwareConcurrency??4)-1)),r="./worldgen_trees.wasm"){if(typeof Worker>"u")return null;try{const c=new Oh,s=new URL(r,location.href).href;for(let f=0;f<l;f+=1){const h=new Worker(new URL(""+new URL("growWorker-B1vhxpPZ.js",import.meta.url).href,import.meta.url),{type:"module"});h.postMessage({init:s}),h.onmessage=v=>{const m=c.waiting.get(v.data.id);m&&(c.waiting.delete(v.data.id),c.busy[m.worker]-=1,v.data.data?m.resolve(v.data.data):m.reject(new Error(v.data.error??"worker failed")))},c.workers.push(h),c.busy.push(0)}return c}catch{return null}}get inFlight(){return this.busy.reduce((l,r)=>l+r,0)}get capacity(){return this.workers.length*_2}grow(l,r){let c=0;for(let f=1;f<this.busy.length;f+=1)this.busy[f]<this.busy[c]&&(c=f);const s=this.next++;return this.busy[c]+=1,new Promise((f,h)=>{this.waiting.set(s,{resolve:f,reject:h,worker:c}),this.workers[c].postMessage({id:s,spec:l,lod:r})})}dispose(){for(const l of this.workers)l.terminate();this.workers.length=0}}const Di=7,el=256,z2=typeof location<"u"&&new URLSearchParams(location.search).get("treedebug")==="nobump"?"true":"false",A2=typeof location<"u"&&new URLSearchParams(location.search).get("treedebug")==="nodisp"?"0.0":"1.0",E2=`
#ifndef USE_INSTANCING
attribute float aTreeKind;
attribute vec4 aSegA;
attribute vec4 aSegB;
attribute vec4 aLeafPos;
attribute vec4 aLeafDir;
attribute vec4 aLeafNor;
attribute vec4 aLeafShape;
attribute vec4 aLeafTint;
attribute float aTreeId;
#endif
uniform sampler2D uTreeTable;
varying float vTreeKind;
varying vec4 vTreeColour;
varying vec4 vTreeA;
varying vec4 vTreeB;
varying vec2 vBarkAR;
varying float vAbove;

#ifndef USE_INSTANCING
vec4 treeRow(float id, int k) {
  int i = int(id + 0.5);
  return texelFetch(uTreeTable, ivec2((i & ${el-1}) * ${Di} + k, i >> 8), 0);
}

float treeHash(vec3 p) {
  return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453);
}

// One vertex of a branch or a leaf: where it is, which way it faces.
void treeShape(out vec3 pos, out vec3 nor) {
  vTreeKind = aTreeKind;
  if (aTreeKind < 1.5) {
    vec3 axis = aSegB.xyz - aSegA.xyz;
    float len = max(length(axis), 1e-4);
    vec3 w = axis / len;
    vec3 refv = abs(w.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0);
    vec3 u = normalize(cross(refv, w));
    vec3 v = cross(w, u);
    vec4 bark = treeRow(aTreeId, 3);
    float t = clamp(position.y, 0.0, 1.0);
    // Each tube runs a little past both ends, so where a branch bends the joint is
    // overlapped wood and not a crack.
    float ext = min(0.8 * max(aSegA.w, aSegB.w), 0.35 * len) / len;
    // A tube that lies wholly below the ground (the planted foot of a trunk) is not
    // extended past its top: the overlap would stand out of the ground as a ring.
    float extTop = (aSegB.y < 0.001 && aSegA.y < -0.1) ? 0.0 : ext;
    float tt = mix(-ext, 1.0 + extTop, position.y);
    // The taper carries on through the extension, so it meets the next tube's surface.
    float r = max(mix(aSegA.w, aSegB.w, tt), 0.002);
    // Bark is not a cylinder: ridges and furrows run along it and shift the surface.
    vec3 radialW = u * position.x + v * position.z;
    // The angle about the axis in the world's own frame, so the relief is the same on
    // both tubes where two overlap, whatever way each happens to be oriented.
    float ang = atan(radialW.z, radialW.x);
    vec3 centre = mix(aSegA.xyz, aSegB.xyz, tt);
    float hsh = treeHash(vec3(float(aTreeId), 3.7, 1.3));
    float ridge = sin(ang * 5.0 + centre.y * 0.8 + hsh * 6.0) + 0.6 * sin(ang * 11.0 - centre.y * 1.9 + hsh * 11.0) + 0.35 * sin(ang * 23.0 + centre.y * 3.1);
    float flare = r > 0.05 ? 1.0 : 0.0;
    r *= 1.0 + flare * bark.w * 0.11 * ridge * ${A2};
    vec3 radial = u * position.x + v * position.z;
    pos = centre + radial * r;
    nor = normalize(radial * len + w * (aSegA.w - aSegB.w));
    vTreeColour = vec4(bark.rgb, 1.0);
    vTreeA = vec4(w, bark.w);
    vTreeB = vec4(pos, 0.0);
    vBarkAR = vec2(ang, r);
    vAbove = pos.y - treeRow(aTreeId, 6).y;
  } else {
    float form = treeRow(aTreeId, 0).w;
    vec4 foliage = treeRow(aTreeId, 0);
    vec4 autumn = treeRow(aTreeId, 1);
    vec4 bloom = treeRow(aTreeId, 2);
    vec4 extra = treeRow(aTreeId, 4);
    vec4 crown = treeRow(aTreeId, 5);
    float len = aLeafPos.w;
    vec3 d = normalize(aLeafDir.xyz);
    vec3 n = normalize(aLeafNor.xyz - d * dot(aLeafNor.xyz, d));
    vec3 sd = cross(d, n);
    vec4 sh = aLeafShape;
    vec4 tn = aLeafTint;

    // A flower where the tree is in bloom, a leaf elsewhere.
    float lot = treeHash(aLeafPos.xyz * 7.3 + tn.xyz);
    bool flower = lot < bloom.w;
    float f = flower ? 10.0 + form : form;

    float hw = 0.5;
    if (flower) hw = 0.5;
    else if (form < 0.5 || (form > 1.5 && form < 2.5) || form > 4.5 && form < 5.5) hw = clamp(0.5 * extra.y * (0.9 + 0.25 * sh.z), 0.14, 0.62);
    else if (form < 1.5) hw = 0.62;
    else if (form < 3.5) hw = 0.62;
    else if (form < 4.5) hw = 0.38;
    else hw = 0.6;

    float x = position.x;
    float y = position.y;
    float curl = (sh.w - 0.5) * 2.0;
    if (aTreeKind > 2.5) { hw = 0.55; curl = 0.0; }
    pos = aLeafPos.xyz + d * (len * y) + sd * (len * hw * x);
    pos += n * len * (curl * 0.30 * y * y + 0.16 * hw * x * x * (1.0 - 0.5 * y));
    pos -= d * len * abs(curl) * 0.08 * y * y;
    nor = normalize(n - sd * 0.32 * x - d * curl * 0.5 * y);

    // Colour: the tree's foliage, this leaf's own hue, shade and age, and whether
    // it has turned yet.
    float turned = clamp((autumn.w * 1.25 - tn.w * 0.5) / 0.35, 0.0, 1.0);
    vec3 col = foliage.rgb * (0.80 + 0.40 * tn.x);
    col.g *= 0.94 + 0.12 * tn.x;
    col *= mix(0.66, 1.08, tn.y);
    col = mix(col, vec3(0.34, 0.26, 0.12), 0.55 * pow(tn.z, 3.0));
    vec3 aut = autumn.rgb * (0.75 + 0.5 * tn.x) * mix(0.8, 1.05, tn.y);
    col = mix(col, aut, turned);
    col = mix(col, col * vec3(1.22, 1.28, 0.62), extra.x);
    if (flower) col = bloom.rgb * (0.88 + 0.24 * tn.x);

    // Where this leaf sits in the crown, as a (squashed) ellipsoid: 1 at the lit outer
    // surface, 0 on the axis. Light reaching a leaf falls off steeply with depth, and
    // faster under the crown than on top of it, so the inside is deep shade, the underside
    // dark, and the sunlit skin bright: the contrast that makes a crown read as a volume.
    vec3 rel = (aLeafPos.xyz - crown.xyz) / vec3(max(extra.w, 0.5), max(crown.w, 0.5), max(extra.w, 0.5));
    float nrm = length(rel);
    float depthIn = clamp(1.0 - nrm, 0.0, 1.0);
    float under = smoothstep(-0.2, -0.9, rel.y);
    float ao = mix(1.0, 0.42, smoothstep(0.0, 0.55, depthIn));
    ao *= 1.0 - 0.45 * under;
    // The same noise that breaks a crown into clumps: lobes of light and dark.
    float lobe = treeHash(floor(aLeafPos.xyz * 0.9)) * 0.5 + 0.5;
    ao *= mix(0.78, 1.12, lobe);
    // Shade is cooler and bluer (skylight). The sun's own warmth comes from the
    // light; doubling it here as well took the blue out of every sunlit crown.
    vec3 shaded = col * vec3(0.55, 0.78, 0.82);
    vec3 sunlit = col * vec3(1.08, 1.06, 0.97);
    col = mix(shaded, sunlit, clamp(ao, 0.0, 1.0)) * clamp(0.38 + 0.80 * ao, 0.38, 1.15);
    vTreeColour = vec4(col, tn.y * ao);
    vTreeA = sh;
    vTreeB = vec4(x * hw, y, f, hw);
    vBarkAR = vec2(0.0);
    vAbove = 99.0;
  }
}
#endif
`,R2=`
vec3 objectNormal;
{
#ifndef USE_INSTANCING
  if (aTreeKind > 0.5) {
    vec3 tp;
    treeShape(tp, objectNormal);
  } else
#endif
  {
    vTreeKind = 0.0;
    vTreeColour = vec4(0.0);
    vTreeA = vec4(0.0);
    vTreeB = vec4(0.0);
    objectNormal = vec3(normal);
  }
}
#ifdef USE_TANGENT
  vec3 objectTangent = vec3(tangent.xyz);
#endif
`,N2=`
vec3 transformed;
{
#ifndef USE_INSTANCING
  if (aTreeKind > 0.5) {
    vec3 tn;
    treeShape(transformed, tn);
  } else
#endif
  {
    vTreeKind = 0.0;
    vTreeColour = vec4(0.0);
    vTreeA = vec4(0.0);
    vTreeB = vec4(0.0);
    transformed = vec3(position);
  }
}
#ifdef USE_ALPHAHASH
  vPosition = vec3(position);
#endif
`,D2=`
varying float vTreeKind;
varying vec4 vTreeColour;
varying vec4 vTreeA;
varying vec4 vTreeB;
varying vec2 vBarkAR;
varying float vAbove;

float tHash(vec3 p) {
  // Wrapped, then a Hoskins-style hash: stable far from the origin and not degenerate at it.
  p = mod(p, vec3(251.0, 241.0, 239.0));
  p = fract(p * 0.1031);
  p += dot(p, p.zyx + 31.32);
  return fract((p.x + p.y) * p.z);
}

float tNoise(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(mix(tHash(i), tHash(i + vec3(1, 0, 0)), f.x), mix(tHash(i + vec3(0, 1, 0)), tHash(i + vec3(1, 1, 0)), f.x), f.y),
    mix(mix(tHash(i + vec3(0, 0, 1)), tHash(i + vec3(1, 0, 1)), f.x), mix(tHash(i + vec3(0, 1, 1)), tHash(i + vec3(1, 1, 1)), f.x), f.y),
    f.z);
}

// Worley cells in space: F1, F2 and a per-cell id. F2 - F1 is the network of edges
// between cells, which is what the furrows between bark plates are. In world space, so
// it is seamless over every joint and every branch.
vec3 tWorley(vec3 p) {
  vec3 ip = floor(p);
  vec3 fp = fract(p);
  float f1 = 8.0;
  float f2 = 8.0;
  float id = 0.0;
  for (int k = -1; k <= 1; k++) {
    for (int j = -1; j <= 1; j++) {
      for (int i = -1; i <= 1; i++) {
        vec3 g = vec3(float(i), float(j), float(k));
        vec3 cell = ip + g;
        vec3 o = vec3(tHash(cell + 1.7), tHash(cell + 5.3), tHash(cell + 9.1));
        float d = length(g + o - fp);
        if (d < f1) { f2 = f1; f1 = d; id = tHash(cell + 13.0); }
        else if (d < f2) { f2 = d; }
      }
    }
  }
  return vec3(f1, f2, id);
}

float sdSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a;
  vec2 ba = b - a;
  float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  return length(pa - ba * h);
}

// Not an exact distance, but zero on the outline and right in sign and scale.
float sdEllipse(vec2 p, vec2 c, vec2 ab, float ang) {
  vec2 q = p - c;
  float cs = cos(ang);
  float sn = sin(ang);
  q = vec2(cs * q.x + sn * q.y, -sn * q.x + cs * q.y);
  return (length(q / ab) - 1.0) * min(ab.x, ab.y);
}

// The outline of one leaf, in units of its own length; negative inside. q.x is
// across the blade from the midrib, q.y along it from the stalk. 'vein' is how
// much of a vein this spot is.
float leafOutline(vec2 q, float form, float hw, vec4 sh, out float vein) {
  vein = 0.0;
  float t = q.y;
  float asym = sh.z - 0.5;
  if (form > 9.5) {
    // A flower: five petals about a centre.
    vec2 v = q - vec2(0.0, 0.5);
    float r = length(v);
    float th = atan(v.x, v.y);
    float R = 0.34 * (0.72 + 0.28 * abs(cos(2.5 * th + sh.z * 6.0)));
    vein = 1.0 - smoothstep(0.0, 0.07, r);
    return r - R;
  }
  if (form < 0.5 || (form > 1.5 && form < 2.5) || (form > 4.5 && form < 5.5)) {
    float a = form < 0.5 ? 0.62 + 0.38 * sh.z : (form < 2.5 ? 0.9 : 0.8);
    float b = form < 0.5 ? mix(0.95, 0.55, sh.y) : (form < 2.5 ? mix(0.8, 0.5, sh.y) : mix(1.3, 0.9, sh.y));
    float qx = q.x - asym * 0.14 * sin(3.14159 * t);
    float wn = pow(max(sin(3.14159 * pow(clamp(t, 0.0, 1.0), a)), 0.0), b);
    if (form > 1.5 && form < 2.5) {
      wn *= 1.0 + 0.09 * sh.x * (abs(fract(t * (9.0 + 9.0 * sh.x)) - 0.5) * 2.0 - 0.5);
    }
    float side = hw * 0.96 * wn * (1.0 + asym * 0.5 * sign(qx));
    float d = abs(qx) - side;
    float mid = 1.0 - smoothstep(0.004, 0.010 + 0.006 * (1.0 - t), abs(qx));
    float nv = 5.0 + 5.0 * sh.x + (form > 4.5 ? 2.0 : 0.0);
    float ph = t * nv - abs(qx) / max(hw, 0.1) * nv * 0.55;
    float lines = smoothstep(0.40, 0.5, abs(fract(ph) - 0.5));
    lines *= 1.0 - smoothstep(0.7, 0.95, abs(qx) / max(side, 1e-3));
    lines *= smoothstep(0.04, 0.12, t);
    vein = max(mid * step(t, 0.97), lines * 0.8);
    // The stalk, below the blade.
    d = min(d, sdSeg(q, vec2(0.0), vec2(0.0, 0.05)) - 0.010);
    return d;
  }
  if (form < 1.5) {
    // Palmately lobed: plane, maple.
    vec2 v = q - vec2(0.0, 0.40);
    float r = length(v);
    float th = atan(v.x, v.y);
    float lobe = 0.5 + 0.5 * cos(6.2832 * th);
    float E = (0.30 + 0.55 * sh.x) * (1.0 - smoothstep(2.1, 2.8, abs(th)));
    float R = 0.30 * (1.0 + E * pow(lobe, 1.4 + 1.2 * sh.y)) * (1.0 + asym * 0.25 * sin(th));
    float d = r - R;
    vein = pow(1.0 - abs(sin(3.14159 * th)), 14.0) * (1.0 - smoothstep(0.75, 0.98, r / R)) * step(abs(th), 2.3);
    vein = max(vein, (1.0 - smoothstep(0.0, 0.015, abs(q.x))) * step(q.y, 0.4) * step(0.03, q.y));
    d = min(d, sdSeg(q, vec2(0.0), vec2(0.0, 0.4)) - 0.010);
    return d;
  }
  if (form < 3.5) {
    // A shoot of needles: a flat feathery fan, a rachis down the middle with needles combed
    // out on both sides, so the spray reads as a soft filled shape and not a few hairs.
    vec2 v = q - vec2(0.0, 0.04);
    float r = length(v);
    float th = atan(v.x, v.y);
    float spread = 0.62 + 0.30 * sh.x;
    float teeth = 0.80 + 0.20 * abs(sin(th * (9.0 + 6.0 * sh.y) + sh.z * 6.0));
    float R = 0.96 * teeth * (1.0 - 0.18 * abs(th) / spread);
    float d = max(r - R, (abs(th) - spread) * max(r, 0.12));
    vein = (1.0 - smoothstep(0.0, 0.018, abs(q.x))) * step(0.04, q.y) * 0.7;
    return d;
  }
  if (form < 4.5) {
    // A compound leaf: leaflets in pairs on a rachis, one at the end.
    float d = sdSeg(q, vec2(0.0), vec2(0.0, 1.0)) - 0.007;
    vein = 1.0 - smoothstep(0.0, 0.012, d);
    for (int i = 0; i < 6; i++) {
      float fi = float(i);
      float ty = 0.15 + 0.125 * fi;
      float sz = 1.0 - 0.07 * fi;
      for (int s = 0; s < 2; s++) {
        float sg = s == 0 ? -1.0 : 1.0;
        vec2 c = vec2(sg * 0.14 * sz, ty + 0.06);
        float de = sdEllipse(q, c, vec2(0.15, 0.058) * sz, -sg * 0.95 + (sh.z - 0.5) * 0.3);
        d = min(d, de);
      }
    }
    d = min(d, sdEllipse(q, vec2(0.0, 0.93), vec2(0.05, 0.12), 1.5708));
    return d;
  }
  // A fan: ginkgo.
  vec2 v = q - vec2(0.0, 0.12);
  float r = length(v);
  float th = atan(v.x, v.y);
  float R = 0.86 * (1.0 + 0.05 * cos(th * 9.0 + sh.x * 5.0)) * (1.0 - 0.30 * exp(-th * th / 0.012));
  float d = max(r - R, (abs(th) - 1.05) * max(r, 0.1));
  vein = pow(abs(cos(th * 8.0)), 24.0) * step(0.06, r) * (1.0 - smoothstep(0.8, 1.0, r / R));
  d = min(d, sdSeg(q, vec2(0.0), vec2(0.0, 0.14)) - 0.010);
  return d;
}

// A leaf card: a clump of many small leaves inside a ragged round envelope, the way far
// foliage is drawn in games. uv is the card's [-1,1]^2.
vec3 cardHash(vec2 c) {
  vec3 p = fract(vec3(c.xyx) * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yzx + 33.33);
  return fract((p.xxy + p.yzz) * p.zyx);
}

float cardCoverage(vec2 uv, float seed, out float vein, out float inner) {
  vec2 g = uv * 3.6 + seed;
  vec2 base = floor(g);
  float dmin = 1e3;
  float shade = 0.5;
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      vec2 cell = base + vec2(float(i), float(j));
      vec3 h = cardHash(cell);
      vec2 c = cell + 0.5 + (h.xy - 0.5) * 0.9;
      float a = h.z * 6.2832;
      vec2 l = g - c;
      l = vec2(cos(a) * l.x + sin(a) * l.y, -sin(a) * l.x + cos(a) * l.y);
      float d = length(l / vec2(0.42, 0.85)) - 1.0;
      if (d < dmin) { dmin = d; shade = h.x; }
    }
  }
  float r = length(uv * vec2(1.0, 0.92));
  float wob = 0.12 * (cardHash(floor(uv * 4.0 + seed)).x - 0.5);
  float env = 1.0 - r + wob;
  float aa = max(fwidth(dmin), 1e-4);
  float cover = clamp(0.5 - dmin / aa, 0.0, 1.0) * clamp(env / 0.12, 0.0, 1.0);
  vein = 0.5 * shade;
  inner = clamp(-dmin / 0.6, 0.0, 1.0) * clamp(env * 2.0, 0.0, 1.0);
  return cover;
}

// Coverage of the blade at this fragment, 0 outside the outline and 1 inside.
float treeLeafCoverage(out float vein, out float inner) {
  if (vTreeKind > 2.5) return cardCoverage(vTreeB.xy / vec2(max(vTreeB.w, 0.2), 0.5) - vec2(0.0, 1.0), vTreeA.x * 37.0, vein, inner);
  float d = leafOutline(vTreeB.xy, vTreeB.z, vTreeB.w, vTreeA, vein);
  float aa = max(fwidth(d), 1e-5);
  inner = clamp(-d / 0.08, 0.0, 1.0);
  // A feature thinner than a pixel (a needle, a twig of leaflets, a distant leaf)
  // must fade towards the mass it belongs to, not vanish: grow the outline by half
  // a pixel, so nothing is ever drawn thinner than one.
  d -= 0.5 * aa;
  return clamp(0.5 - d / aa, 0.0, 1.0);
}
`,k2=`
float tBark = 0.0;
// PBR channels for bark, applied after the albedo: cavity occlusion and roughness.
float tBarkAO = 1.0;
float tBarkRough = 1.0;
if (vTreeKind > 0.5) {
  if (vTreeKind < 1.5) {
    vec3 axis = normalize(vTreeA.xyz);
    float fissure = vTreeA.w;
    float vert = smoothstep(0.5, 0.9, abs(axis.y));
    vec3 q = vTreeB.xyz;
    float R = max(vBarkAR.y, 0.004);
    // Metres of bark per pixel. Furrows and pits are a centimetre or less across, so
    // from a few metres away they are sub-pixel; drawn at full contrast they alias into
    // black dots that crawl as the camera moves. Fade them out as they stop resolving,
    // leaving the soft plate-scale tone that a real trunk shows from a distance.
    float barkPx = length(fwidth(q));
    float detail = 1.0 - smoothstep(0.004, 0.022, barkPx);
    // Plates about ten centimetres across the grain and several times that along it.
    vec3 sq = vec3(1.0, 1.0, 1.0);
    // Plate size by species: a deeply fissured trunk has plates a hand across, a lightly
    // ridged one a thumb across.
    float plateK = mix(20.0, 10.0, clamp(fissure, 0.0, 1.0));
    vec3 qa = q * plateK;
    vec3 qb = q * plateK * 2.0;
    float vv = vert;
    qa.y = mix(qa.y, qa.y * 0.07, vv);
    qb.y = mix(qb.y, qb.y * 0.22, vv);
    vec3 wv = vec3(tNoise(qa * 0.35), tNoise(qa * 0.35 + 7.0), tNoise(qa * 0.35 + 17.0)) - 0.5;
    qa += wv * 1.6;
    vec3 wa = tWorley(qa);
    // Ragged edges: the furrow wanders, and pinches shut in places.
    float edge = wa.y - wa.x + (tNoise(qa * 2.3 + 3.0) - 0.5) * 0.22 + (tNoise(qa * 7.0) - 0.5) * 0.08;
    // The furrow's soft edge is never narrower than a pixel: a hard threshold on a
    // sub-pixel feature steps in blocks, and the height-derived normal steps with it.
    float pxA = barkPx * plateK * 1.4;
    float furrow = 1.0 - smoothstep(0.0, 0.045 + 0.06 * fissure + pxA, edge);
    float rounding = smoothstep(0.0, 0.42, edge);
    vec3 wb = tWorley(qb + wv * 1.5);
    float crack = (1.0 - smoothstep(0.0, 0.05 + pxA * 2.0, wb.y - wb.x + (tNoise(qb * 1.5) - 0.5) * 0.12)) * (1.0 - furrow) * 0.6;
    float grain = tNoise(vec3(q.x * 40.0 + q.z * 40.0, q.y * 6.0, 0.5));
    float fine = tNoise(q * 200.0);
    float along = q.y;
    float plateId = wa.z;
    float dome = 1.0 - smoothstep(0.0, 0.75, wa.x);
    float plate = 0.35 + 0.65 * plateId;
    // Height in metres: each plate is a low dome, split by deep furrows, cracked across and fibrous.
    float h = (1.0 - furrow) * (0.020 + 0.040 * dome) * (0.7 + 0.8 * fissure) - crack * 0.004 + grain * 0.003;
    // Plates that have flaked off show bare wood.
    float flake = smoothstep(0.88, 0.95, plateId) * smoothstep(0.30, 0.55, tNoise(q * 5.0));
    float wornMask = 0.0;
    tBark = h * smoothstep(0.025, 0.07, R) * (0.35 + 0.65 * detail) * 0.6;
    float woodGrain = 0.55 + 0.45 * sin(q.x * 90.0 + q.z * 90.0 + 9.0 * tNoise(q * vec3(18.0, 4.0, 18.0)));
    vec3 woodCol = mix(vec3(0.30, 0.13, 0.045), vec3(0.78, 0.43, 0.15), woodGrain) * (0.8 + 0.4 * fine);
    // Bark itself: warm grey-brown, each plate its own tone, silvered on the high ones, near-black in the furrows.
    // Colour by age of the wood: thin young twigs are warm tan-brown, old thick limbs
    // dark brown. Only smooth-barked species (plane, ginkgo) stay pale, and mottled.
    float thick = smoothstep(0.015, 0.14, R);
    vec3 youngC = vec3(0.34, 0.26, 0.185);
    vec3 oldC = vec3(0.285, 0.215, 0.155);
    vec3 woody = mix(youngC, oldC, thick);
    float smoothBark = 1.0 - smoothstep(0.18, 0.40, fissure);
    // London plane: cream-grey, with the pale inner bark showing where the outer plates
    // have flaked away. The species colour only tints it; the old warm multiplier made
    // every plane trunk read orange-brown.
    vec3 paleC = mix(vec3(0.52, 0.46, 0.34), vTreeColour.rgb * vec3(1.15, 1.10, 0.95), 0.2);
    vec3 base = mix(woody, mix(paleC, woody, 0.15 * thick), smoothBark);
    base *= mix(vec3(1.0), vTreeColour.rgb / max(dot(vTreeColour.rgb, vec3(0.33)), 0.02) * 0.9, 0.18);
    vec3 plateCol = base * (0.94 + 0.10 * plate) * (1.0 + (grain - 0.5) * 0.14 * detail) * (0.96 + 0.08 * dome);
    // Wood, not stone: bark is fibrous, long streaks of lighter and darker fibre running
    // with the grain (the axis is vertical, so the noise is stretched along y), ridge
    // crowns lighter than the grooves between them, and hue that wanders between warm
    // red-brown and olive-grey from one plate to the next. Stone is uniform in hue and
    // is cut by closed polygonal cracks.
    float fibre = tNoise(vec3(q.x * 70.0 + q.z * 70.0, q.y * 3.0, 0.7));
    float fibre2 = tNoise(vec3(q.x * 180.0 + q.z * 180.0, q.y * 9.0, 3.1));
    float woodiness = 1.0 - 0.6 * smoothBark;
    plateCol *= 1.0 + woodiness * detail * (0.40 * (fibre - 0.5) + 0.22 * (fibre2 - 0.5));
    plateCol *= mix(0.78 + 0.44 * rounding, 1.0, smoothBark);
    plateCol *= mix(vec3(1.0), vec3(1.14, 0.96, 0.78), tNoise(q * vec3(5.0, 1.2, 5.0) + 13.0) * woodiness);
    // Mottling on smooth bark: flaked patches of olive-grey and cream.
    float mott = tNoise(q * 6.0 + 21.0);
    plateCol = mix(plateCol, plateCol * vec3(0.92, 0.95, 0.88), smoothBark * smoothstep(0.5, 0.75, mott) * 0.25);
    // Mottling of a plane trunk: broad, soft, low-contrast patches of olive-grey and
    // greyer cream, a hand's width or more across, equally wide and tall. Real trunks
    // are pale with gentle tonal variation; hard, tall, high-contrast patches read as
    // camouflage or zebra stripes.
    float mottBig = tNoise(q * 3.0 + 41.0);
    float mottMid = tNoise(q * 7.0 + 63.0);
    float mPatch = smoothstep(0.34, 0.68, mottBig * 0.75 + mottMid * 0.25);
    float mDark = smoothstep(0.55, 0.90, tNoise(q * 4.5 + 87.0));
    plateCol = mix(plateCol, plateCol * vec3(0.70, 0.74, 0.56), smoothBark * mPatch * 0.75);
    plateCol = mix(plateCol, plateCol * vec3(0.72, 0.64, 0.52), smoothBark * mDark * 0.30);
    vec3 creviceCol = vec3(0.135, 0.100, 0.072);
    // Real bark is matte and low in saturation, and varies a great deal in value over a
    // metre: weathering, damp, where rain runs down it. Plastic is uniform and clean.
    float lum0 = dot(plateCol, vec3(0.30, 0.59, 0.11));
    plateCol = mix(vec3(lum0), plateCol, mix(1.0, 0.9, smoothBark));
    float weather = tNoise(q * vec3(1.6, 0.35, 1.6) + 5.0);
    float streak = tNoise(vec3(q.x * 9.0 + q.z * 9.0, q.y * 0.8, 3.0));
    plateCol *= mix(0.95 + 0.55 * weather, 0.90 + 0.20 * weather, smoothBark);
    plateCol *= mix(0.88 + 0.24 * streak, 0.96 + 0.08 * streak, smoothBark);
    // Fine pitting and a dusting of grit, so no surface is perfectly clean.
    plateCol *= 1.0 - detail * 0.08 + detail * 0.08 * tNoise(q * 320.0);
    // Young wood is smooth: bark only fissures into plates once a limb is a few
    // centimetres thick. On a twig a centimetre across, plates ten centimetres wide
    // put its whole surface in a furrow, and every twig drew near-black.
    float fissured = smoothstep(0.025, 0.07, R) * (1.0 - 0.9 * smoothBark);
    vec3 col = mix(plateCol, creviceCol, clamp((furrow * 0.45 + crack * 0.12) * fissured * detail, 0.0, 1.0));
    // Cavity occlusion is its own channel, applied to ambient light only: a furrow is
    // dark because little sky reaches into it, not because its albedo is black. Doing it
    // in albedo is what made bark a field of black dots.
    float cavity = clamp(furrow * 0.9 + crack * 0.3, 0.0, 1.0) * fissured;
    tBarkAO = 1.0 - 0.45 * cavity * mix(0.5, 1.0, detail);
    // Dry bark is rough everywhere; plate faces polished by weather are a little less so.
    tBarkRough = 0.97 - 0.07 * (1.0 - cavity) * smoothstep(0.3, 0.9, plateId);
    // Planted in the ground: soil splashed up the foot, damp and dark where the wood meets
    // the earth, and less light reaching a surface so close to it.
    float foot = 1.0 - smoothstep(-0.2, 0.9, vAbove);
    float splash = (1.0 - smoothstep(0.0, 0.9, vAbove)) * (0.55 + 0.45 * tNoise(q * 14.0));
    vec3 soil = vec3(0.060, 0.043, 0.030);
    col = mix(col, col * 0.45 + soil * 0.9, clamp(splash * 0.9 + foot * 0.7, 0.0, 0.95));
    col *= mix(0.40, 1.0, smoothstep(0.0, 1.8, vAbove));
    col = mix(col, woodCol, wornMask);
    // Bark is among the darkest things in a street (5 - 15 % reflectance) and
    // grey-brown: at twice that and warmer, trunks read as terracotta.
    col = mix(vec3(dot(col, vec3(0.30, 0.59, 0.11))), col, 0.72) * 0.56;
    // Lichen and damp in patches, on the shaded faces.
    float lichen = smoothstep(0.66, 0.84, tNoise(q * 4.5 + 9.0));
    col = mix(col, col * vec3(0.78, 1.18, 0.62) + vec3(0.01, 0.02, 0.0), lichen * 0.0);
    diffuseColor.rgb = col;
  } else {
    float vein;
    float inner;
    float cover = treeLeafCoverage(vein, inner);
    // Sunlit plane and broadleaf canopy is yellow-green and lighter than the species
    // reflectance suggests once the shade between leaves is handled by the lights.
    // A leaf's own reflectance: mid green, not lime. The brightness of a sunlit
    // crown comes from the sun and from light through the leaf, not from albedo.
    vec3 col = vTreeColour.rgb * vec3(1.02, 1.04, 0.76);
    col = mix(col, col * 1.22 + vec3(0.02, 0.025, 0.0), vein * 0.6);
    col *= 0.88 + 0.12 * inner;
    diffuseColor.rgb = col;
    diffuseColor.a = cover;
  }
}
`,J0=typeof location<"u"?new URLSearchParams(location.search).get("treedebug"):null,U2=`
if (vTreeKind > 0.5 && vTreeKind < 1.5 && !${z2}) {
  // Bump from the bark height (metres), by screen-space derivatives.
  vec3 sx = dFdx(-vViewPosition);
  vec3 sy = dFdy(-vViewPosition);
  float hx = dFdx(tBark);
  float hy = dFdy(tBark);
  vec3 r1 = cross(sy, normal);
  vec3 r2 = cross(normal, sx);
  float det = dot(sx, r1);
  vec3 grad = sign(det) * (hx * r1 + hy * r2);
  // The tilt is bounded: derivatives are per 2x2 pixel quad, so an unbounded one flips
  // the normal in blocks wherever the height jumps, and those blocks go black.
  vec3 tilt = grad / max(abs(det), 1e-12);
  float tl = length(tilt);
  tilt *= min(1.0, 0.35 / max(tl, 1e-6));
  normal = normalize(normal - tilt);
}
`,O2=`
${J0==="normal"?"if (vTreeKind > 0.5) { totalEmissiveRadiance = normal * 0.5 + 0.5; diffuseColor.rgb = vec3(0.0); }":""}
${J0==="albedo"?"if (vTreeKind > 0.5) { totalEmissiveRadiance = diffuseColor.rgb; diffuseColor.rgb = vec3(0.0); }":""}
${J0==="sun"?"if (vTreeKind > 0.5) { totalEmissiveRadiance = vec3(max(dot(normal, directionalLights[0].direction), 0.0)); diffuseColor.rgb = vec3(0.0); }":""}
${J0==="front"?"if (vTreeKind > 0.5) { totalEmissiveRadiance = gl_FrontFacing ? vec3(0.0,1.0,0.0) : vec3(1.0,0.0,0.0); diffuseColor.rgb = vec3(0.0); }":""}
#if NUM_DIR_LIGHTS > 0
if (vTreeKind > 1.5) {
  // Light through a leaf. Chlorophyll absorbs red and blue and passes yellow-green, so
  // what comes out the far side is brighter than the leaf's own reflected colour, and
  // yellower. It needs the sun behind the leaf (seen from the front), and it is strongest
  // when we look toward the sun through the foliage. Scaled by the leaf's exposure to
  // the sun, so leaves deep in the crown do not glow.
  vec3 L = directionalLights[0].direction;
  vec3 V = normalize(vViewPosition);
  float back = max(dot(-normal, L), 0.0);
  float toSun = pow(max(dot(-V, L), 0.0), 3.0);
  float t = 0.26 * pow(back, 0.7) + 0.50 * toSun * (0.35 + 0.65 * back);
  float seen = smoothstep(0.08, 0.60, vTreeColour.a);
  vec3 a = max(diffuseColor.rgb, vec3(1e-3));
  float m = max(max(a.r, a.g), a.b);
  vec3 hue = a / m;
  // A leaf transmits about what it reflects in the green (5 - 10 %), and a
  // quarter of that in the blue; at twice that, every back-lit leaf glowed lime.
  vec3 through = pow(hue, vec3(0.80, 0.42, 1.6)) * vec3(0.85, 1.0, 0.5);
  // Transmitted light is sunlight like any other: it needs the sun to reach the
  // leaf (the shadow map says whether it does), and it leaves the leaf diffusely,
  // so it carries the same 1/pi as reflected light. Without either, every leaf
  // in a crown glowed lime whether or not it was lit, at twice the brightness
  // of a leaf in full sun, and a canopy seen from below had no dark in it.
  // Looked up a clump's depth toward the sun: a leaf lit from behind must not be
  // shadowed by itself, and light does carry through a few leaves.
  float sunShade = 1.0;
  #if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
    if ( receiveShadow ) sunShade = getShadow( directionalShadowMap[ 0 ], directionalLightShadows[ 0 ].shadowMapSize, directionalLightShadows[ 0 ].shadowIntensity, directionalLightShadows[ 0 ].shadowBias * 5.0, directionalLightShadows[ 0 ].shadowRadius, vDirectionalShadowCoord[ 0 ] );
  #endif
  totalEmissiveRadiance += through * (m * 0.9 + 0.006) * directionalLights[0].color * (t * 2.2 * RECIPROCAL_PI) * seen * sunShade;
}
#endif
`;class B2{uniform;data;capacity;free=[];constructor(l=16){this.capacity=l*el,this.data=new Float32Array(el*Di*l*4);const r=new ha(this.data,el*Di,l,Qn,rp);r.minFilter=qs,r.magFilter=qs,r.generateMipmaps=!1,r.needsUpdate=!0,this.uniform={value:r},this.free.push([0,this.capacity])}allocate(l){for(;;){const r=this.free.findIndex(([,c])=>c>=l);if(r>=0){const[c,s]=this.free[r];return s===l?this.free.splice(r,1):this.free[r]=[c+l,s-l],c}this.grow(Math.max(l,this.capacity))}}release(l,r){this.free.push([l,r]),this.free.sort((s,f)=>s[0]-f[0]);const c=[];for(const s of this.free){const f=c[c.length-1];f&&f[0]+f[1]===s[0]?f[1]+=s[1]:c.push([s[0],s[1]])}this.free=c}grow(l){const r=Math.ceil((this.capacity+l)/el),c=new Float32Array(el*Di*r*4);c.set(this.data);const s=this.capacity;this.data=c,this.capacity=r*el;const f=this.uniform.value;f.dispose(),f.image={data:c,width:el*Di,height:r},f.needsUpdate=!0,this.release(s,this.capacity-s)}put(l,r){const c=((l>>8)*el*Di+(l&el-1)*Di)*4;r.forEach((s,f)=>this.data.set(s,c+f*4)),this.uniform.value.needsUpdate=!0}}const fu=new B2;function H2(o){let l=o.replace("#include <common>",`#include <common>
${E2}`);return l.includes("#include <beginnormal_vertex>")&&(l=l.replace("#include <beginnormal_vertex>",R2)),l.replace("#include <begin_vertex>",N2)}function Pc(o,l){const r=o.onBeforeCompile,c=`tree-${l}`,s=o.customProgramCacheKey?.bind(o);o.customProgramCacheKey=()=>`${s?s():""}${c}`,o.onBeforeCompile=(f,h)=>{r?.(f,h),f.uniforms.uTreeTable=fu.uniform,f.vertexShader=H2(f.vertexShader);let v=f.fragmentShader;v=v.replace("void main() {",`${D2}
void main() {`),l==="lit"?(v=v.replace("#include <color_fragment>",`#include <color_fragment>
${k2}`),v=v.replace("#include <normal_fragment_maps>",`#include <normal_fragment_maps>
${U2}`),v=v.replace("#include <roughnessmap_fragment>",`#include <roughnessmap_fragment>
if (vTreeKind > 0.5 && vTreeKind < 1.5) roughnessFactor = tBarkRough;`),v=v.replace("#include <aomap_fragment>",`#include <aomap_fragment>
if (vTreeKind > 0.5 && vTreeKind < 1.5) { reflectedLight.indirectDiffuse *= tBarkAO * vec3(1.12, 0.96, 0.78); reflectedLight.indirectSpecular *= tBarkAO; }
// Sky reaches the skin of a crown and little of its inside: the leaf's depth in the crown occludes its ambient light.
if (vTreeKind > 1.5) { float crownAO = mix(0.40, 1.0, smoothstep(0.05, 0.70, vTreeColour.a)); reflectedLight.indirectDiffuse *= crownAO; reflectedLight.indirectSpecular *= crownAO; }`),v=v.replace("#include <emissivemap_fragment>",`#include <emissivemap_fragment>
${O2}`)):l==="depth"?v=v.replace("#include <alphamap_fragment>",`#include <alphamap_fragment>
if (vTreeKind > 1.5) {
  float tv; float ti;
  diffuseColor.a = treeLeafCoverage(tv, ti);
  // A crown is not opaque: sun reaches the ground through gaps between leaf clumps.
  // Hash the shadow-map texel in 2x2 blocks and let a share of leaves cast nothing, so
  // the ground gets dappled light and not one solid shadow.
  vec2 gp = floor(gl_FragCoord.xy * 0.5);
  float gh = fract(sin(dot(gp, vec2(12.9898, 78.233))) * 43758.5453);
  if (gh < 0.34) diffuseColor.a = 0.0;
}`):v=v.replace("#include <normal_fragment_begin>",`#include <normal_fragment_begin>
if (vTreeKind > 1.5) { float tv; float ti; if (treeLeafCoverage(tv, ti) < 0.5) discard; }`),f.fragmentShader=v},o.needsUpdate=!0}function L2(){const o=new Xe({color:16777215,roughness:1,metalness:0,envMapIntensity:.1});Pc(o,"lit");const l=new Xe({color:16777215,roughness:.88,metalness:0,envMapIntensity:.6,side:it,alphaTest:.5,alphaToCoverage:!1});Pc(l,"lit");const r=new m1({depthPacking:p1});Pc(r,"depth");const c=new m1({depthPacking:p1,alphaTest:.5});return c.side=it,Pc(c,"depth"),{wood:o,leaf:l,woodDepth:r,leafDepth:c,dispose(){o.dispose(),l.dispose(),r.dispose(),c.dispose()}}}let $0=null;function j2(){if($0)return $0;const o=64,l=document.createElement("canvas");l.width=o,l.height=o;const r=l.getContext("2d");if(r){const s=r.createRadialGradient(o/2,o/2,0,o/2,o/2,o/2);s.addColorStop(0,"rgba(255,255,255,0.95)"),s.addColorStop(.35,"rgba(255,255,255,0.55)"),s.addColorStop(1,"rgba(255,255,255,0)"),r.fillStyle=s,r.fillRect(0,0,o,o)}const c=new Mu(l);return $0=new zn({map:c,color:723205,transparent:!0,opacity:.6,depthWrite:!1,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2}),$0}const F2=[16,10,7,5];function q2(o){const l=o+1,r=new Float32Array(l*2*3),c=new Float32Array(l*2*3),s=new Float32Array(l*2).fill(1);for(let v=0;v<l;v+=1){const m=v/o*Math.PI*2,d=Math.cos(m),x=Math.sin(m);for(let b=0;b<2;b+=1){const T=(v*2+b)*3;r[T]=d,r[T+1]=b,r[T+2]=x,c[T]=d,c[T+2]=x}}const f=[];for(let v=0;v<o;v+=1){const m=v*2,d=m+1,x=m+2,b=m+3;f.push(m,x,d,d,x,b)}const h=new cp;return h.setAttribute("position",new Qt(r,3)),h.setAttribute("normal",new Qt(c,3)),h.setAttribute("aTreeKind",new Qt(s,1)),h.setIndex(f),h}function G2(o){const l=o===0?2:1,r=o===0||o===1?2:1,c=o>=2?3:2,s=[],f=[],h=[];for(let x=0;x<=l;x+=1)for(let b=0;b<=r;b+=1)s.push(b/r*2-1,x/l,0),f.push(0,0,1),h.push(c);const v=[],m=r+1;for(let x=0;x<l;x+=1)for(let b=0;b<r;b+=1){const T=x*m+b;v.push(T,T+1,T+m,T+1,T+m+1,T+m)}const d=new cp;return d.setAttribute("position",new ct(s,3)),d.setAttribute("normal",new ct(f,3)),d.setAttribute("aTreeKind",new ct(h,1)),d.setIndex(v),d}class V2{constructor(l,r,c={},s=null){this.grower=l,this.pool=s,this.trees=r,this.lodDistances=c.lodDistancesM??[22,45,160],this.farM=c.farM??1500,this.season=c.season??.5,this.rowBase=fu.allocate(r.length),this.materials=L2(),this.rowDone=new Uint8Array(r.length),this.group.name="unique-forest";const f=c.chunkM??64,h=new Map;r.forEach((v,m)=>{const d=Math.floor(v.x/f),x=Math.floor(v.z/f),b=`${d},${x}`;let T=h.get(b);T||(T={key:b,trees:[],min:new ot(1/0,1/0,1/0),max:new ot(-1/0,-1/0,-1/0),centre:new Zt,lod:-1,wanted:-1,distance:1/0,wood:null,thin:null,leaf:null,decal:null,job:null},h.set(b,T),this.chunks.push(T)),T.trees.push(m);const A=v.height*.7;T.min.min(new ot(v.x-A,v.y,v.z-A)),T.max.max(new ot(v.x+A,v.y+v.height*1.05,v.z+A))});for(const v of this.chunks)v.centre.set((v.min.x+v.max.x)/2,(v.min.z+v.max.z)/2);this.stats.chunks=this.chunks.length}group=new Aa;chunks=[];trees;rowBase;materials;rowDone;lodDistances;farM;season;casting=!0;generation=0;stats={chunks:0,built:0,trees:0,segments:0,leaves:0,growMs:0,jobs:0};get pending(){let l=0;for(const r of this.chunks)r.wanted>=0&&r.lod!==r.wanted&&(l+=1);return l}get treeCount(){return this.trees.length}setSeason(l){if(!(Math.abs(l-this.season)<1e-4)){this.season=l,this.generation+=1,this.rowDone.fill(0);for(const r of this.chunks)r.job=null,r.lod=-1}}setCasting(l){if(l!==this.casting){this.casting=l;for(const r of this.chunks)this.applyCasting(r)}}applyCasting(l){const r=this.casting&&l.lod>=0&&l.lod<=2;l.wood&&(l.wood.castShadow=r),l.thin&&(l.thin.castShadow=!1),l.leaf&&(l.leaf.castShadow=r)}wantedLevel(l,r){if(l>this.farM)return-2;const[c,s,f]=this.lodDistances,h=v=>r>=0&&r<=v?1.1:.92;return l<c*h(0)?0:l<s*h(1)?1:l<f*h(2)?2:3}update(l,r){const c=performance.now();let s=!1;const f=[];for(const h of this.chunks){const v=Math.max(h.min.x-l.x,0,l.x-h.max.x),m=Math.max(h.min.y-l.y,0,l.y-h.max.y),d=Math.max(h.min.z-l.z,0,l.z-h.max.z);if(h.distance=Math.sqrt(v*v+m*m+d*d),h.wanted=this.wantedLevel(h.distance,h.lod),h.wanted===-2){h.job=null,(h.wood?.visible||h.leaf?.visible)&&(this.hide(h),s=!0);continue}h.lod!==h.wanted?(h.job&&h.job.lod!==h.wanted&&(h.job=null),f.push(h)):h.wood&&!h.wood.visible&&(h.wood.visible=!0,h.thin&&(h.thin.visible=!0),h.leaf&&(h.leaf.visible=!0),s=!0)}this.stats.jobs=f.length,f.sort((h,v)=>h.distance-v.distance);for(const h of f){if(performance.now()-c>=r)break;h.job??={chunk:h,lod:h.wanted,next:0,grown:[],requested:0,arrived:0,generation:this.generation,failed:!1},this.advance(h.job,c+r)&&(s=!0)}return s}hide(l){l.wood&&(l.wood.visible=!1),l.thin&&(l.thin.visible=!1),l.leaf&&(l.leaf.visible=!1)}advance(l,r){if(this.pool)return this.advanceAsync(l);const{chunk:c}=l,s=this.generation;for(;l.next<c.trees.length;){const f=c.trees[l.next],h=this.trees[f],v=performance.now(),m=this.grower.grow({species:h.species,seed:h.seed,height:h.height,openness:h.openness,age:h.age,season:this.season,health:h.health,lift:h.lift},l.lod);if(this.stats.growMs+=performance.now()-v,this.rowDone[f]||this.writeRow(f,m),l.grown.push(m),l.next+=1,performance.now()>=r&&l.next<c.trees.length)return!1}return s!==this.generation?!1:(this.finish(l),!0)}advanceAsync(l){const{chunk:r}=l,c=this.pool;for(;l.requested<r.trees.length&&c.inFlight<c.capacity;){const s=l.requested;l.requested+=1;const f=this.trees[r.trees[s]],h=performance.now();c.grow({species:f.species,seed:f.seed,height:f.height,openness:f.openness,age:f.age,season:this.season,health:f.health,lift:f.lift},l.lod).then(v=>{this.stats.growMs+=performance.now()-h,l.grown[s]=v,l.arrived+=1}).catch(()=>{l.failed=!0,l.arrived+=1})}return l.arrived<r.trees.length?!1:l.failed||l.generation!==this.generation||r.job!==l?(r.job=null,!1):(r.trees.forEach((s,f)=>{this.rowDone[s]||this.writeRow(s,l.grown[f])}),this.finish(l),!0)}writeRow(l,r){const c=s=>[...s];fu.put(this.rowBase+l,[[...c(r.foliage),r.leafForm],[...c(r.autumnColour),r.autumn],[...c(r.bloomColour),r.bloom],[...c(r.bark).map(s=>s*1.3),r.fissure],[r.flush,r.leafAspect,r.cover,r.crownRadius],[this.trees[l].x,this.trees[l].y+r.crownBase+.5*(r.height-r.crownBase),this.trees[l].z,.5*(r.height-r.crownBase)],[this.trees[l].x,this.trees[l].y,this.trees[l].z,r.crownBase]]),this.rowDone[l]=1}finish(l){const{chunk:r,lod:c,grown:s}=l;let f=0,h=0;for(const K of s)f+=K.segmentCount,h+=K.leafCount;const v=new Float32Array(f*4),m=new Float32Array(f*4),d=new Uint16Array(f),x=new Float32Array(h*4),b=new Int8Array(h*4),T=new Int8Array(h*4),A=new Uint8Array(h*4),R=new Uint8Array(h*4),L=new Uint16Array(h);let S=0,j=0;s.forEach((K,B)=>{const ee=r.trees[B],be=this.trees[ee],{x:C,y:Q,z:me}=be;for(let F=0;F<K.segmentCount;F+=1){const pe=F*8,ve=(S+F)*4;v[ve]=K.segments[pe]+C,v[ve+1]=K.segments[pe+1]+Q,v[ve+2]=K.segments[pe+2]+me,v[ve+3]=K.segments[pe+3],m[ve]=K.segments[pe+4]+C,m[ve+1]=K.segments[pe+5]+Q,m[ve+2]=K.segments[pe+6]+me,m[ve+3]=K.segments[pe+7],d[S+F]=this.rowBase+ee}S+=K.segmentCount;for(let F=0;F<K.leafCount;F+=1){const pe=F*4,ve=(j+F)*4;x[ve]=K.leafPlacement[pe]+C,x[ve+1]=K.leafPlacement[pe+1]+Q,x[ve+2]=K.leafPlacement[pe+2]+me,x[ve+3]=K.leafPlacement[pe+3],L[j+F]=this.rowBase+ee}b.set(K.leafDirection,j*4),T.set(K.leafNormal,j*4),A.set(K.leafShape,j*4),R.set(K.leafTint,j*4),j+=K.leafCount});const P=new Jv;new Eh(r.min,r.max).getBoundingSphere(P),P.radius+=2;const k=[],_=[];for(let K=0;K<f;K+=1)(Math.max(v[K*4+3],m[K*4+3])<.02?_:k).push(K);const $=(K,B)=>{const ee=new Float32Array(K.length*4),be=new Float32Array(K.length*4),C=new Uint16Array(K.length);K.forEach((me,F)=>{ee.set(v.subarray(me*4,me*4+4),F*4),be.set(m.subarray(me*4,me*4+4),F*4),C[F]=d[me]});const Q=q2(B);return Q.setAttribute("aSegA",new Yl(ee,4)),Q.setAttribute("aSegB",new Yl(be,4)),Q.setAttribute("aTreeId",new Yl(C,1)),Q.instanceCount=K.length,Q.boundingSphere=P.clone(),Q},Z=$(k,F2[c]),le=$(_,3),W=G2(c);W.setAttribute("aLeafPos",new Yl(x,4)),W.setAttribute("aLeafDir",new Yl(b,4,!0)),W.setAttribute("aLeafNor",new Yl(T,4,!0)),W.setAttribute("aLeafShape",new Yl(A,4,!0)),W.setAttribute("aLeafTint",new Yl(R,4,!0)),W.setAttribute("aTreeId",new Yl(L,1)),W.instanceCount=h,W.boundingSphere=P.clone();const J=new mt(Z,this.materials.wood);J.customDepthMaterial=this.materials.woodDepth,J.receiveShadow=!0,J.name=`forest/${r.key}/wood`;const ye=new mt(le,this.materials.wood);ye.receiveShadow=!1,ye.name=`forest/${r.key}/twigs`;const Me=new mt(W,this.materials.leaf);Me.customDepthMaterial=this.materials.leafDepth,Me.receiveShadow=!0,Me.name=`forest/${r.key}/leaf`;const G=[],N=[];r.trees.forEach((K,B)=>{const ee=this.trees[K],be=Math.max(1.6,s[B].trunkRadius*7+.8),C=ee.y+.03;G.push(ee.x-be,C,ee.z-be,ee.x+be,C,ee.z-be,ee.x+be,C,ee.z+be,ee.x-be,C,ee.z+be),N.push(0,0,1,0,1,1,0,1)});const se=new $t;se.setAttribute("position",new ct(G,3)),se.setAttribute("uv",new ct(N,2));const ne=[];for(let K=0;K<r.trees.length;K+=1)ne.push(K*4,K*4+2,K*4+1,K*4,K*4+3,K*4+2);se.setIndex(ne);const U=new mt(se,j2());U.renderOrder=1,U.frustumCulled=!1,U.name=`forest/${r.key}/contact`,U.userData.noOcclusion=!0,this.release(r),r.decal=U,this.group.add(U),r.wood=J,r.thin=ye,this.group.add(ye),r.leaf=Me,r.lod=c,r.job=null,this.group.add(J,Me),this.applyCasting(r),this.recount()}release(l){for(const r of[l.wood,l.thin,l.leaf])r&&(r.removeFromParent(),r.geometry.dispose());l.wood=null,l.thin=null,l.leaf=null,l.decal&&(l.decal.removeFromParent(),l.decal.geometry.dispose(),l.decal=null)}recount(){let l=0,r=0,c=0,s=0;for(const f of this.chunks)!f.wood||!f.leaf||(l+=1,r+=f.trees.length,c+=f.wood.geometry.instanceCount+(f.thin?f.thin.geometry.instanceCount:0),s+=f.leaf.geometry.instanceCount);Object.assign(this.stats,{built:l,trees:r,segments:c,leaves:s})}dispose(){for(const l of this.chunks)this.release(l);this.materials.dispose(),fu.release(this.rowBase,this.trees.length),this.group.removeFromParent()}}let k1=null,Tp=null;function K2(o){return k1??=Uh.load(o).then(l=>(Tp=l,l)).catch(l=>(console.warn("tree grower unavailable:",l),null)),k1}function P2(){return Tp}function Y2(...o){let l=2654435769,r=2246822507;for(const c of o){const s=Math.round(c*8)|0;l=Math.imul(l^s,2246822507),l^=l>>>13,r=Math.imul(r+l+668265263,3266489909),r^=r>>>16}return l=Math.imul(l^l>>>15,739982445),r=Math.imul(r^r>>>12,695872825),(r>>>0&2097151)*4294967296+(l>>>0)}let lh;function W2(){return lh===void 0&&(lh=new URLSearchParams(location.search).get("workers")==="0"?null:Oh.create()),lh}function sh(o,l){return(Math.sin(o*12.9898+l*78.233)*43758.5453%1+1)%1}function X2(o,l,r){const c=[],s=[],f=[],h=new Set,v=new Map;for(const d of o){if(!d.key.startsWith("tree/"))continue;s.push(d.mesh),d.far&&s.push(d.far),f.push(d);const x=d.mesh.geometry;x.boundingBox||x.computeBoundingBox();const b=x.boundingBox?.max.y??0;v.set(d.key,Math.max(v.get(d.key)??0,b))}const m=Number(r)%1000003;for(const d of f){if(h.has(d.key))continue;h.add(d.key);const x=d.key.split("/")[1],b=l.speciesIndex(x),T=b>=0?b:Math.max(0,l.speciesIndex("xiang-zhang")),A=v.get(d.key)||10,R=d.matrices;for(let L=0;L<d.count;L+=1){const S=L*16,j=Math.hypot(R[S+4],R[S+5],R[S+6]),P=R[S+12],k=R[S+13],_=R[S+14],$=Y2(m,P,_,T);c.push({x:P,y:k,z:_,species:T,height:Math.max(2,A*j),seed:$,openness:.55+.4*sh(P,_),age:.55+.45*sh(_,P+3.1),health:.85+.15*sh(P+1.7,_-.4),lift:0})}}return{trees:c,replaced:s,sets:f}}function Z2(o,l){const r=P2();if(!r)return null;const c=o.lodSets.length>0?o.lodSets:[...o.instanced.entries()].map(([m,d])=>({mesh:d,key:m,count:d.count,matrices:d.instanceMatrix.array.slice(0,d.count*16),far:null})),s=X2(c,r,l.seed);if(s.trees.length===0)return null;const f=new V2(r,s.trees,{lodDistancesM:as.treeLodM,farM:as.treeFarM},W2());for(const m of s.replaced)m.removeFromParent();const h=new Set(s.sets);o.lodSets=o.lodSets.filter(m=>!h.has(m));const v=[];o.group.traverse(m=>{m.isInstancedMesh&&m.name.startsWith("tree/")&&v.push(m)});for(const m of v)m.removeFromParent();for(const m of[...o.instanced.keys()])m.startsWith("tree/")&&o.instanced.delete(m);return f}const al={yard:4,parking:5,asphaltLot:6,plaza:7,lawn:8,carParkBase:9},Cp=`
float gHash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float gNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(gHash(i), gHash(i + vec2(1.0, 0.0)), f.x),
             mix(gHash(i + vec2(0.0, 1.0)), gHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
// Coverage of a line w metres wide every period metres, fading to its mean
// share once the line is under a pixel.
float gLine(float c, float period, float w, float fw) {
  float d = abs(fract(c / period + 0.5) - 0.5) * period;
  float cov = clamp((w * 0.5 + fw * 0.5 - d) / max(fw, 1e-4), 0.0, 1.0);
  float mean = min(1.0, w / period);
  return mix(cov, mean, smoothstep(0.3 * period, 0.7 * period, fw));
}
float gBox(vec2 p, vec2 lo, vec2 hi) {
  vec2 s = step(lo, p) * step(p, hi);
  return s.x * s.y;
}
vec3 gContainer(float h) {
  if (h < 0.18) return vec3(0.46, 0.17, 0.12);
  if (h < 0.34) return vec3(0.12, 0.22, 0.38);
  if (h < 0.48) return vec3(0.16, 0.33, 0.24);
  if (h < 0.60) return vec3(0.62, 0.36, 0.10);
  if (h < 0.74) return vec3(0.50, 0.52, 0.52);
  if (h < 0.86) return vec3(0.40, 0.30, 0.20);
  return vec3(0.70, 0.68, 0.62);
}
vec3 groundSurface(float kind, vec3 base, vec2 p, float fw, float seed) {
  vec2 q = p + seed * 97.0;
  float low = gNoise(q / 31.0);
  float mid = gNoise(q / 6.3 + 7.0);
  float fine = gNoise(q / 0.45);
  float grain = 1.0 - smoothstep(0.15, 0.6, fw);
  vec3 c = base * (0.88 + 0.24 * low) * (0.94 + 0.12 * mid);
  c *= mix(1.0, 0.92 + 0.16 * fine, grain);
  if (kind < 4.5) {
    // Concrete yard: slab tone, joints, wheel wear, oil, container stacks.
    vec2 cell = floor(q / 5.0);
    float tone = 0.92 + 0.16 * gHash(cell + 3.0);
    float joint = max(gLine(q.x, 5.0, 0.03, fw), gLine(q.y, 5.0, 0.03, fw));
    c *= tone * (1.0 - 0.5 * joint);
    float lane = smoothstep(0.35, 0.5, gNoise(vec2(q.x / 55.0, q.y / 2.2)));
    c *= 1.0 - 0.10 * lane * (1.0 - smoothstep(0.5, 3.0, fw));
    float oil = smoothstep(0.62, 0.9, gNoise(q / 2.6 + 11.0));
    c *= 1.0 - 0.14 * oil * (1.0 - smoothstep(0.8, 3.0, fw));
    vec2 blockSize = vec2(42.0, 30.0);
    vec2 block = floor(q / blockSize);
    vec2 local = q - block * blockSize;
    float stacked = step(gHash(block + seed * 13.0), 0.33);
    if (stacked > 0.5) {
      vec2 rel = vec2((local.x - 8.0) / 12.19, (local.y - 7.0) / 2.59);
      float inside = gBox(rel, vec2(0.0, 0.0), vec2(2.0, 6.0));
      vec2 box = floor(rel);
      float h = gHash(box + block * 7.0);
      vec2 inBox = fract(rel);
      float gap = 1.0 - gBox(inBox, vec2(0.012, 0.03), vec2(0.988, 0.97));
      vec3 box3 = gContainer(h) * (0.85 + 0.3 * gHash(box + 5.0));
      // Corrugation ribs along the side, 0.26 m pitch.
      box3 *= 1.0 - 0.10 * grain * step(0.5, fract(q.y / 0.26));
      box3 *= 1.0 - 0.25 * gap;
      float showBoxes = 1.0 - smoothstep(0.4, 2.4, fw);
      vec3 meanC = mix(c, vec3(0.42, 0.34, 0.28), 0.09);
      c = mix(meanC, mix(c, box3, inside), showBoxes);
    }
  } else if (kind < 5.5) {
    // (Far form only: the metre-scale scene uses carParkBase.)
    // Car park: 16.6 m double-loaded module along z, 2.5 m bays along x.
    float v = mod(q.y, 16.6);
    float inStall = 1.0 - step(5.3, v) * (1.0 - step(11.3, v));
    float depth = v < 5.3 ? v : 16.6 - v;
    float bayX = q.x / 2.5;
    float paint = gLine(q.x, 2.5, 0.1, fw) * inStall;
    float endA = 1.0 - smoothstep(0.05, 0.05 + max(fw, 0.02), abs(v - 5.3));
    float endB = 1.0 - smoothstep(0.05, 0.05 + max(fw, 0.02), abs(v - 11.3));
    paint = max(paint, max(endA, endB) * 0.9);
    c *= 1.0 - 0.10 * (1.0 - inStall) * gNoise(vec2(q.x / 9.0, q.y / 2.0));
    float row = floor(q.y / 16.6) + (v > 8.3 ? 0.5 : 0.0);
    float oil = smoothstep(0.62, 0.78, gNoise(vec2(floor(bayX), row) * 3.1 + q / 1.6)) * inStall;
    c *= 1.0 - 0.28 * oil * (1.0 - smoothstep(0.5, 3.0, fw));
    float sid = gHash(vec2(floor(bayX), row) + seed * 5.0);
    float occupied = step(sid, 0.55) * inStall;
    float across = fract(bayX);
    float car = occupied * gBox(vec2(across, depth), vec2(0.14, 0.45), vec2(0.86, 4.85));
    float tint = gHash(vec2(floor(bayX), row) + 9.0);
    vec3 paintC = tint < 0.30 ? vec3(0.62) : tint < 0.50 ? vec3(0.05) : tint < 0.72 ? vec3(0.32, 0.33, 0.35) : tint < 0.84 ? vec3(0.42, 0.10, 0.08) : vec3(0.10, 0.16, 0.30);
    float glass = gBox(vec2(across, depth), vec2(0.2, 1.3), vec2(0.8, 3.6));
    vec3 carC = mix(paintC, vec3(0.05, 0.06, 0.07), glass * 0.65);
    float showCar = 1.0 - smoothstep(0.5, 2.2, fw);
    vec3 meanCar = mix(c, vec3(0.32), 0.19 * inStall);
    c = mix(meanCar, mix(c, carC, car), showCar);
    c = mix(c, vec3(0.78, 0.77, 0.70), paint * 0.8);
  } else if (kind < 6.5) {
    // Asphalt lot: oil, patches, cracks, painted lane lines.
    // Oil drips collect in rounded stains, soft at the edge, darkest at the core.
    float oil = smoothstep(0.58, 0.95, gNoise(q / 3.1 + 31.0)) * (0.6 + 0.4 * gNoise(q / 0.5));
    c *= 1.0 - 0.20 * oil * (1.0 - smoothstep(0.8, 4.0, fw));
    vec2 pc = floor(q / 14.0);
    float repair = step(gHash(pc + 41.0), 0.14) * gBox(fract(q / 14.0), vec2(0.15, 0.25), vec2(0.85, 0.7));
    c *= 1.0 - 0.18 * repair;
    float crack = smoothstep(0.46, 0.5, gNoise(vec2(q.x / 0.9, q.y / 14.0) + 21.0));
    c *= 1.0 - 0.06 * crack * grain;
    float lane = max(gLine(q.x + 4.0, 28.0, 0.12, fw), gLine(q.y + 9.0, 28.0, 0.12, fw)) * step(0.35, gHash(floor(q / 28.0) + seed));
    c = mix(c, vec3(0.62, 0.52, 0.18), lane * 0.55);
  } else if (kind < 7.5) {
    // Plaza: granite pavers, expansion joints, planting beds.
    vec2 pv = floor(q / 0.6);
    float paver = 0.95 + 0.10 * gHash(pv);
    float joints = max(gLine(q.x, 0.6, 0.012, fw), gLine(q.y, 0.6, 0.012, fw));
    float expansion = max(gLine(q.x, 6.0, 0.04, fw), gLine(q.y, 6.0, 0.04, fw));
    c *= paver * (1.0 - 0.18 * joints) * (1.0 - 0.28 * expansion);
    vec2 block = floor(q / vec2(34.0, 26.0));
    vec2 local = q - block * vec2(34.0, 26.0);
    float bed = step(gHash(block + seed * 3.0), 0.30) * gBox(local, vec2(6.0, 9.0), vec2(26.0, 14.0));
    vec3 green = vec3(0.17, 0.27, 0.11) * (0.8 + 0.4 * gNoise(q / 0.7));
    c = mix(c, green, bed);
  } else if (kind > 8.5) {
    // Car-park base: worn asphalt, tyre-polished aisles and oil stains. Bays and
    // cars are real geometry (buildings/parking.rs), so none are painted here.
    float aisle = smoothstep(0.55, 0.8, gNoise(vec2(q.x / 40.0, q.y / 3.0) + 5.0));
    c *= 1.0 - 0.07 * aisle * (1.0 - smoothstep(0.5, 3.0, fw));
    float oil = smoothstep(0.62, 0.9, gNoise(q / 2.2 + 17.0)) * (0.6 + 0.4 * gNoise(q / 0.5));
    c *= 1.0 - 0.18 * oil * (1.0 - smoothstep(0.8, 4.0, fw));
    vec2 pc = floor(q / 9.0);
    float repair = step(gHash(pc + 23.0), 0.10) * gBox(fract(q / 9.0), vec2(0.2, 0.2), vec2(0.8, 0.75));
    c *= 1.0 - 0.12 * repair;
  } else {
    // Lawn: mown bands and patchiness.
    float band = step(0.5, fract(q.x / 6.0));
    c *= 1.0 + 0.05 * (band - 0.5) * (1.0 - smoothstep(1.0, 4.0, fw));
    c *= 0.9 + 0.2 * gNoise(q / 2.4 + 3.0);
  }
  return c;
}
`;function ih(o,l){const r=o.onBeforeCompile;return o.onBeforeCompile=(c,s)=>{r?.call(o,c,s),c.vertexShader=c.vertexShader.replace("#include <common>",`#include <common>
varying vec2 vGroundP;`).replace("#include <begin_vertex>",`#include <begin_vertex>
vGroundP = position.xz;`),c.fragmentShader=c.fragmentShader.replace("#include <common>",`#include <common>
varying vec2 vGroundP;
`+Cp).replace("#include <color_fragment>",`#include <color_fragment>
        diffuseColor.rgb = groundSurface(${l.toFixed(1)}, diffuseColor.rgb, vGroundP, length(fwidth(vGroundP)), 0.0);`)},o.customProgramCacheKey=()=>`ground-${l}`,o}const Ui="京津沪渝冀豫云辽黑湘皖鲁新苏浙赣鄂桂甘晋蒙陕吉闽贵粤青藏川宁琼",hu="ABCDEFGHJKLMNPQRSTUVWXYZ",_p="0123456789",Br=16,zp=5;function Q2(){const o={width:64,height:112},l=document.createElement("canvas");l.width=o.width*Br,l.height=o.height*zp;const r=l.getContext("2d");r.fillStyle="#000",r.fillRect(0,0,l.width,l.height),r.fillStyle="#fff",r.textAlign="center",r.textBaseline="middle",[...Ui,...hu,..._p].forEach((s,f)=>{const h=f%Br*o.width+o.width/2,v=Math.floor(f/Br)*o.height+o.height/2;r.save(),r.translate(h,v+4);const m=f<Ui.length;r.font=`bold ${m?62:104}px "Noto Sans SC", "PingFang SC", "Microsoft YaHei", "DIN Alternate", "Arial Narrow", Arial, sans-serif`,r.scale(m?.98:.8,m?1.5:1),r.fillText(s,0,0),r.restore()});const c=new Mu(l);return c.colorSpace=Rh,c.anisotropy=8,c}function I2(){const o=new Xe({color:16777215,roughness:.4,map:Q2()});return o.onBeforeCompile=l=>{l.fragmentShader=l.fragmentShader.replace("#include <map_pars_fragment>",`#include <map_pars_fragment>
float plateHash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
float plateGlyph(float index, vec2 cell) {
  if (cell.x < 0.04 || cell.x > 0.96 || cell.y < 0.02 || cell.y > 0.98) return 0.0;
  float column = mod(index, ${Br}.0);
  float row = floor(index / ${Br}.0);
  return texture2D(map, vec2((column + cell.x) / ${Br}.0, 1.0 - (row + 1.0 - cell.y) / ${zp}.0)).r;
}`).replace("#include <map_fragment>",`
#ifdef USE_COLOR
  vec3 registration = vColor.rgb;
#else
  vec3 registration = vec3(0.37, 0.0, 0.21);
#endif
  // The number as a whole number: an interpolated tint is not exactly equal
  // from pixel to pixel, and a hash of it would be noise.
  float plateSeed = floor(registration.r * 8192.0 + 0.5);
  float plateGreen = step(0.5, registration.g);
  float plateCity = floor(registration.b * 1024.0 + 0.5) / 1024.0;
  vec2 plateAt = vMapUv;
  float plateCount = 7.0 + plateGreen;
  float plateGap = 0.06;
  float plateCell = (1.0 - 0.10 - plateGap) / plateCount;
  float plateX = plateAt.x - 0.05;
  bool plateInGap = plateX > 2.0 * plateCell && plateX < 2.0 * plateCell + plateGap;
  if (plateX > 2.0 * plateCell) plateX -= plateGap;
  float plateSlot = floor(plateX / plateCell);
  vec2 plateIn = vec2(fract(plateX / plateCell), (plateAt.y - 0.17) / 0.66);
  float plateLocal = step(plateHash(plateSeed + 0.31), 0.86);
  float plateProvince = floor(mix(plateHash(plateSeed + 0.57), plateCity, plateLocal) * ${Ui.length}.0);
  float plateLetter = ${Ui.length}.0 + floor(mix(plateHash(plateSeed + 0.73), fract(plateCity * 57.3), plateLocal) * ${hu.length}.0);
  float plateRoll = plateHash(plateSeed + plateSlot * 0.113 + 0.07);
  float plateIndex = plateRoll < 0.3
    ? ${Ui.length}.0 + floor(plateRoll / 0.3 * ${hu.length}.0)
    : ${Ui.length+hu.length}.0 + floor((plateRoll - 0.3) / 0.7 * ${_p.length}.0);
  if (plateSlot < 0.5) plateIndex = plateProvince;
  else if (plateSlot < 1.5) plateIndex = plateLetter;
  // A new-energy plate's third character says what kind: D electric, F other.
  else if (plateGreen > 0.5 && plateSlot < 2.5) plateIndex = ${Ui.length}.0 + (plateHash(plateSeed + 0.91) < 0.7 ? 3.0 : 5.0);
  float plateInk = (plateInGap || plateSlot < 0.0 || plateSlot >= plateCount) ? 0.0 : plateGlyph(plateIndex, plateIn);
  float plateAspect = 3.2;
  vec2 plateDot = (plateAt - vec2(0.05 + 2.0 * plateCell + plateGap * 0.5, 0.5)) * vec2(plateAspect, 1.0);
  plateInk = max(plateInk, (1.0 - smoothstep(0.035, 0.05, length(plateDot))) * (1.0 - plateGreen));
  vec2 plateEdge = min(plateAt, 1.0 - plateAt) * vec2(plateAspect, 1.0);
  float plateRim = min(plateEdge.x, plateEdge.y);
  float plateLine = smoothstep(0.035, 0.045, plateRim) * (1.0 - smoothstep(0.075, 0.085, plateRim));
  vec3 plateGround = mix(
    vec3(0.010, 0.045, 0.36),
    mix(vec3(0.10, 0.50, 0.22), vec3(0.80, 0.90, 0.82), smoothstep(0.1, 0.9, plateAt.y)),
    plateGreen
  );
  vec3 plateText = mix(vec3(0.92), vec3(0.015), plateGreen);
  diffuseColor.rgb = mix(plateGround, plateText, max(plateInk, plateLine));`).replace("#include <color_fragment>","")},o}function J2(){const o=(l,r)=>new Xe({color:r,...l});return[["car/body",new jc({color:16777215,roughness:.34,metalness:0,clearcoat:1,clearcoatRoughness:.045,envMapIntensity:1})],["car/glass",new jc({color:1713192,roughness:.03,metalness:0,transparent:!0,opacity:.8,side:it,depthWrite:!1,envMapIntensity:1.3})],["car/wheel",o({roughness:.9},6974064)],["car/rim",new jc({color:16777215,roughness:.3,metalness:.85,clearcoat:.6,clearcoatRoughness:.12,envMapIntensity:1.1})],["car/trim",o({roughness:.55},1381911)],["car/chrome",o({roughness:.14,metalness:1,envMapIntensity:1.15},13949148)],["car/lens",new jc({color:14673898,roughness:.03,metalness:0,transparent:!0,opacity:.16,depthWrite:!1,envMapIntensity:1.6,clearcoat:1,clearcoatRoughness:.02})],["car/lens.red",new jc({color:9177612,roughness:.05,metalness:0,transparent:!0,opacity:.62,depthWrite:!1,envMapIntensity:1.4,clearcoat:1,clearcoatRoughness:.03})],["car/lamp.front",o({roughness:.25,emissive:15922943,emissiveIntensity:1.6},16054266)],["car/lamp.rear",o({roughness:.25,emissive:16718354,emissiveIntensity:.9},11538444)],["car/lamp.amber",o({roughness:.22,emissive:16742912,emissiveIntensity:.25},14711312)],["car/interior",o({roughness:.95,side:it},16777215)],["car/plate",I2()],["car/well",o({roughness:.9,side:it},789517)],["car/far.body",o({roughness:.34,metalness:0,envMapIntensity:1},16777215)],["car/far.glass",o({roughness:.12,metalness:.5,envMapIntensity:1.1},1844265)],["car/far.wheel",o({roughness:.92},6974064)]]}const $2=`
varying vec3 vBarkPos;
`,ey=`
varying vec3 vBarkPos;
float bkHash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yxz + 33.33);
  return fract((q.x + q.y) * q.z);
}
float bkNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(bkHash(i), bkHash(i + vec2(1.0, 0.0)), f.x),
             mix(bkHash(i + vec2(0.0, 1.0)), bkHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
`,ty=`
#include <color_fragment>
{
  // Round the trunk by arc length, up it by height.
  float r = max(length(vBarkPos.xz), 0.04);
  vec2 q = vec2(atan(vBarkPos.x, vBarkPos.z) * r, vBarkPos.y);
  float fw = max(length(fwidth(q)), 1e-4);
  // Fissures: ridged noise stretched along the trunk, one plate every ~6 cm.
  float plate = bkNoise(q * vec2(16.0, 2.6) + 3.7);
  float ridge = 1.0 - abs(plate * 2.0 - 1.0);
  float fissure = smoothstep(0.55, 0.95, ridge);
  float crack = bkNoise(q * vec2(34.0, 15.0) + 11.0);
  float detail = 1.0 - smoothstep(0.02, 0.12, fw);
  float coarse = 1.0 - smoothstep(0.004, 0.02, fw);
  float shade = 1.0 - 0.42 * fissure * detail - 0.12 * (crack - 0.5) * detail;
  // Pale lichen and damp: slow patches over the whole trunk.
  float patch = bkNoise(q * vec2(2.2, 1.1) + 29.0);
  vec3 lichen = vec3(1.12, 1.14, 1.0);
  vec3 damp = vec3(0.82, 0.80, 0.78);
  vec3 tone = mix(vec3(1.0), lichen, smoothstep(0.62, 0.85, patch) * 0.5);
  tone = mix(tone, damp, smoothstep(0.30, 0.12, patch) * 0.45);
  diffuseColor.rgb *= mix(1.0, shade, 0.55 + 0.45 * coarse) * tone;
}
`;function ay(o){const l=o.onBeforeCompile;o.onBeforeCompile=(c,s)=>{l?.call(o,c,s),c.vertexShader=c.vertexShader.replace("#include <common>",`#include <common>
${$2}`).replace("#include <begin_vertex>",`#include <begin_vertex>
vBarkPos = position;`),c.fragmentShader=c.fragmentShader.replace("#include <common>",`#include <common>
${ey}`).replace("#include <color_fragment>",ty)};const r=o.customProgramCacheKey.bind(o);return o.customProgramCacheKey=()=>`${r()}|bark`,o.needsUpdate=!0,o}const ny=`
float atHash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float atNoise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(atHash(i), atHash(i + vec2(1.0, 0.0)), f.x), mix(atHash(i + vec2(0.0, 1.0)), atHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
// Two samples of the same texture, the second rotated and rescaled, blended by
// noise so that neighbouring tiles differ. \`restore\` puts back the contrast the
// blend loses (it peaks where both samples are equally weighted).
vec4 antiTileSample(sampler2D t, vec2 uv, float restore) {
  vec4 a = texture2D(t, uv);
#ifdef AT_ALIGNED
  // Laid paving has its joints on one grid that runs with the kerb: the second
  // sample is the same grid moved by whole slabs, never turned or rescaled,
  // or the blend shows a second set of joints at an angle.
  vec4 b = texture2D(t, uv + vec2(0.25, 0.5));
#else
  vec4 b = texture2D(t, mat2(0.8, -0.6, 0.6, 0.8) * uv * 0.61 + vec2(0.37, 0.11));
#endif
  float w = smoothstep(0.30, 0.70, atNoise(uv * 0.17 + 3.1));
  vec4 c = mix(a, b, w);
  // The contrast is restored around the texture's own mean (its top mip level),
  // not around mid grey: ground textures are dark, and stretching them about 0.5
  // would push their colours out of range.
  vec4 mean = textureLod(t, vec2(0.5), 20.0);
  float boost = 1.0 + restore * (1.0 - abs(2.0 * w - 1.0));
  return vec4(max(mean.rgb + (c.rgb - mean.rgb) * boost, vec3(0.0)), c.a);
}
`,oy={asphalt:`
vec3 antiTone(vec2 uv) {
  // uv is in 4 m tiles; world metres = uv * 4.
  vec2 m = uv * 4.0;
  float lo = atNoise(uv * 0.06 + 9.0);
  float mid = atNoise(uv * 0.35);
  float tone = 0.80 + 0.40 * lo + 0.14 * (mid - 0.5);
  // Damp / sun-bleached zones a few tens of metres across: wet-dark patches
  // beside oxidised pale ones (asphalt greys and lightens as the binder weathers).
  float damp = smoothstep(0.58, 0.82, atNoise(uv * 0.11 + 31.0));
  float bleach = smoothstep(0.62, 0.9, atNoise(uv * 0.07 + 57.0));
  tone *= 1.0 - 0.20 * damp + 0.12 * bleach;
  // Independent cut sizes, offsets and repair ages, kept inside each
  // cell even after rotation. Filter the sealant at grazing angles.
  vec2 cell = floor(m / 8.0);
  vec2 local = mod(m, 8.0) - 4.0;
  vec2 shift = vec2(atHash(cell + 17.3), atHash(cell + 31.1)) * 2.2 - 1.1;
  float angle = atHash(cell + 7.2) * 3.14159;
  vec2 axis = vec2(cos(angle), sin(angle));
  vec2 q = mat2(axis, vec2(-axis.y, axis.x)) * (local - shift);
  vec2 extent = vec2(0.75 + 1.55 * atHash(cell + 63.2), 0.4 + 0.95 * atHash(cell + 9.7));
  vec2 edge = abs(q) - extent;
  float sd = max(edge.x, edge.y) + 0.045 * (atNoise(m * 3.0) - 0.5);
  float px = max(0.015, 0.5 * length(fwidth(m)));
  float repair = step(0.86, atHash(cell)) * (1.0 - smoothstep(0.45, 1.5, px));
  float fill = 1.0 - smoothstep(-px, px, sd);
  float seal = (1.0 - smoothstep(0.0, 0.035 + px, abs(sd))) * min(1.0, 0.035 / px);
  tone *= 1.0 - repair * (mix(0.08, 0.32, atHash(cell + 53.1)) * fill + 0.24 * seal);
  // Sealed cracks: a few long, thin, darker lines (two orientations).
  float crack = 1.0 - smoothstep(0.0, 0.035, abs(atNoise(uv * vec2(0.5, 0.045) + 4.0) - 0.5));
  tone *= 1.0 - 0.22 * crack * step(0.55, atNoise(uv * 0.08));
  float crack2 = 1.0 - smoothstep(0.0, 0.03, abs(atNoise(uv * vec2(0.05, 0.6) + 17.0) - 0.5));
  tone *= 1.0 - 0.20 * crack2 * step(0.6, atNoise(uv * 0.09 + 6.0));
  // Alligator cracking in worn zones: a polygon network, only where it is bleached.
  vec2 g = m * 1.7 + 20.0 * atNoise(m * 0.3);
  float net = abs(atNoise(g) - 0.5);
  tone *= 1.0 - 0.18 * (1.0 - smoothstep(0.0, 0.025, net)) * smoothstep(0.55, 0.8, atNoise(uv * 0.13 + 71.0));
  // Oil drips: dark soft blobs ~0.4-1 m, one in about every few cells, each
  // with a rainbow-free dark centre and a faint halo.
  vec2 oc = floor(m / 9.0);
  vec2 of = fract(m / 9.0);
  vec2 centre = vec2(atHash(oc + 3.7), atHash(oc + 8.1));
  float od = length((of - centre) * 9.0 * vec2(1.0, 1.6));
  float oil = (1.0 - smoothstep(0.15, 0.7 + atHash(oc) * 0.5, od)) * step(0.55, atHash(oc + 1.3));
  tone *= 1.0 - 0.32 * oil;
  // Covers are placed by the street mesh, where lane and median widths are known.
  // A hint of warm/cool: aged binder is neutral to slightly warm, never blue.
  return vec3(0.66, 0.71, 0.77) * tone;
}`,grass:`
vec3 antiTone(vec2 uv) {
  float lo = atNoise(uv * 0.045 + 2.0);
  float mid = atNoise(uv * 0.22);
  vec3 lush = vec3(0.63, 0.78, 0.80);
  vec3 dry = vec3(1.08, 0.91, 0.69);
  vec3 c = mix(lush, dry, smoothstep(0.45, 0.80, lo));
  float bare = smoothstep(0.76, 0.90, atNoise(uv * 0.09 + 7.0));
  c = mix(c, vec3(1.40, 1.02, 0.72), bare * 0.55);
  // Mottling at a metre or two: thicker and thinner sward, the mower's
  // overlap, a damp hollow. A lawn seen from a few storeys up is never one
  // flat green.
  float mottle = atNoise(uv * 0.8 + 11.0) * 0.6 + atNoise(uv * 2.3 + 5.0) * 0.4;
  return c * (0.76 + 0.30 * mid) * (0.86 + 0.28 * mottle);
}`,paving:`
vec3 antiTone(vec2 uv) {
  // Slab to slab: each 2 m slab is a slightly different batch of concrete.
  float slab = atHash(floor(uv * 2.0));
  float lo = atNoise(uv * 0.07 + 5.0);
  float stain = smoothstep(0.62, 0.85, atNoise(uv * 0.28 + 1.7));
  float tone = (0.90 + 0.18 * slab) * (0.86 + 0.28 * lo) * (1.0 - 0.18 * stain);
  return vec3(tone * 1.01, tone, tone * 0.98);
}`};function Ri(o,l){const r=l==="grass"?.3:.22;return o.onBeforeCompile=c=>{c.fragmentShader=c.fragmentShader.replace("#include <common>",`#include <common>
${l==="paving"?`#define AT_ALIGNED
`:""}${ny}
${oy[l]}`).replace("#include <map_fragment>",vu.map_fragment.replace("texture2D( map, vMapUv )",`antiTileSample( map, vMapUv, ${r.toFixed(2)} )`).replace("diffuseColor *= sampledDiffuseColor;",`diffuseColor *= sampledDiffuseColor;
	diffuseColor.rgb *= antiTone(vMapUv);`)).replace("#include <normal_fragment_maps>",vu.normal_fragment_maps.split("texture2D( normalMap, vNormalMapUv )").join("antiTileSample( normalMap, vNormalMapUv, 0.0 )"))},o.customProgramCacheKey=()=>`antitile-${l}`,o.needsUpdate=!0,o}const ly=`
uniform float uElevTileW;
float elevHash(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return fract((p.x + p.y) * p.z);
}
`,sy=`
float elevGlass = 0.0;
float elevPaint = 0.0;
vec3 elevF0 = vec3(0.04);
vec3 elevEmit = vec3(0.0);
#ifdef USE_MAP
{
  float cls = sampledDiffuseColor.a * 255.0;
  elevPaint = smoothstep(220.0, 250.0, cls);
  elevGlass = 1.0 - smoothstep(128.0, 168.0, cls);
  vec3 tint = vec3(1.0);
  #if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA )
    tint = vColor.rgb;
  #endif
  vec3 solid = mix(sampledDiffuseColor.rgb, sampledDiffuseColor.rgb * tint, elevPaint);

  // Which window this is: its id in the tile, which tile along and up the wall,
  // and which building (its paint colour).
  vec2 tileIx = floor(vMapUv);
  float wid = floor(cls + 0.5);
  vec3 seed = vec3(wid, tileIx.x * 7.13 + tileIx.y * 131.7, dot(tint, vec3(311.0, 173.0, 59.0)));
  float h1 = elevHash(seed);
  float h2 = elevHash(seed + 17.0);
  float h3 = elevHash(seed + 41.0);
  float h4 = elevHash(seed + 73.0);
  float h5 = elevHash(seed + 97.0);
  float u = sampledDiffuseColor.r;
  float v = sampledDiffuseColor.g;
  float widthM = max(sampledDiffuseColor.b * 5.0, 0.4);
  // Metres of wall per pixel.  A window a few pixels across cannot show a
  // curtain's folds or its edge, and drawing them anyway is what makes a
  // distant tower sparkle; past ~6 cm a pixel the interior fades to what a
  // window averages to.
  float mpp = max(length(dFdx(vMapUv)), length(dFdy(vMapUv))) * uElevTileW;
  float detail = 1.0 - smoothstep(0.05, 0.22, mpp);
  float du = max(fwidth(u), 1e-4) * 1.5;

#if defined( ELEV_SHOP )
  // A shop: a pale back wall, shelves of goods in a run of colours, panel
  // lights in the ceiling, and it lights itself — in daylight a shop interior
  // is about as bright as the shaded pavement outside it.  One in eight is
  // shut and dark.
  // Shelf cells 0.45 m wide and a seventh of the glass high.  Their edges are
  // filtered by the pixel footprint, so a shelf does not sparkle at a grazing
  // angle, and a dark divider between cells makes them read as shelving.
  float cellW = u * widthM / 0.45;
  float fu = max(fwidth(cellW), 1e-4);
  float fv = max(fwidth(v), 1e-4);
  // The goods are smooth value noise over the same grid: a hash at each
  // lattice corner, blended with a smoothstep.  A hard cell index flickers from
  // one pixel to the next at a cell edge; this does not.
  vec2 gp = vec2(cellW, v * 7.0);
  vec2 gi = floor(gp);
  vec2 gf = gp - gi;
  gf = gf * gf * (3.0 - 2.0 * gf);
  float n00 = elevHash(seed + gi.x * 3.1 + gi.y * 7.7);
  float n10 = elevHash(seed + (gi.x + 1.0) * 3.1 + gi.y * 7.7);
  float n01 = elevHash(seed + gi.x * 3.1 + (gi.y + 1.0) * 7.7);
  float n11 = elevHash(seed + (gi.x + 1.0) * 3.1 + (gi.y + 1.0) * 7.7);
  float n = mix(mix(n00, n10, gf.x), mix(n01, n11, gf.x), gf.y);
  // Goods seen through glass are mostly neutral: grey and warm, not a rainbow.
  // A second, slower noise gives each run of shelves its own cast.
  float shelfHue = elevHash(seed + floor(cellW * 0.25) * 5.3 + gi.y * 1.9);
  vec3 goods = vec3(0.20 + 0.50 * n, 0.19 + 0.47 * n, 0.17 + 0.42 * n)
    * mix(vec3(1.0), 0.75 + 0.5 * vec3(shelfHue, fract(shelfHue * 7.3), fract(shelfHue * 13.7)), 0.45);
  float edgeM = min(fract(cellW), 1.0 - fract(cellW));
  goods *= 1.0 - 0.35 * (1.0 - smoothstep(0.067 - fu, 0.067 + fu, edgeM));
  vec3 backWall = mix(vec3(0.55, 0.52, 0.46), vec3(0.62, 0.62, 0.60), h3);
  float inRows = smoothstep(0.06 - fv, 0.06 + fv, v) * (1.0 - smoothstep(0.74 - fv, 0.74 + fv, v));
  float board = smoothstep(0.16 - fv * 7.0, 0.16 + fv * 7.0, fract(v * 7.0));
  float shelf = inRows * board * step(0.30, h2);
  vec3 inside = mix(backWall * 0.7, goods, shelf);
  inside = mix(inside, vec3(0.85), step(0.92, v) * step(fract(u * widthM / 1.5 + h4), 0.32));
  float lit = step(0.12, h1);
  // Shelving is 45 cm cells: it stays readable until a pixel spans about that,
  // far beyond where a curtain fold has gone. Past it the window settles to
  // the dim average of a shop seen through glass, not to a pale board.
  float shopDetail = 1.0 - smoothstep(0.08, 0.30, mpp);
  inside = mix(vec3(0.27, 0.26, 0.24), inside, shopDetail);
  // Its own light, well under the daylight outside: at 0.42 every shopfront
  // was the brightest surface in the street and read as a blank white board.
  elevEmit = inside * 0.20 * mix(0.88, lit, shopDetail);
  inside = inside * 0.10 + vec3(0.008);
#elif defined( ELEV_OFFICE )
  // An office floor: a dark plate under a ceiling of lit panels, half the
  // floors behind venetian blinds; an opaque spandrel at the slab.
  vec3 inside = vec3(0.022, 0.024, 0.027) * (0.6 + 0.8 * h1);
  inside = mix(inside, vec3(0.09, 0.09, 0.09), step(0.86, v));
  float lamp = step(fract(u * widthM / 1.2 + h3), 0.24) * step(0.90, v) * step(h4, 0.8);
  inside += lamp * vec3(0.50, 0.52, 0.50);
  if (h2 < 0.45) {
    float f = 0.15 + 0.85 * h5;
    float slat = 0.75 + 0.25 * step(0.4, fract(v * 55.0));
    inside = mix(inside, vec3(0.42, 0.42, 0.40) * slat, step(1.0 - f, v));
  }
  if (sampledDiffuseColor.b > 0.97) inside = vec3(0.016, 0.017, 0.018);
  // Coated glass passes well under half the light.
  inside *= 0.42;
  inside = mix(vec3(0.030, 0.031, 0.033), inside, detail);
#else
  // The room: dark, a little warmer and lighter towards the ceiling, where the
  // window lights it.
  vec3 room = vec3(0.034, 0.031, 0.028) * (0.55 + 0.9 * h1) * mix(0.7, 1.25, v);
  vec3 inside = room;
  float foldFreq = widthM / 0.11;
  float folds = 1.0 - 0.14 * (1.0 - smoothstep(0.25, 0.6, fwidth(u) * foldFreq))
    * (0.5 - 0.5 * sin(u * foldFreq * 6.2831));
  if (h2 < 0.32) {
    // No curtain: the room, and now and then a lit lamp or a pale wall.
    inside = room * (h3 < 0.12 ? 3.5 : 1.0);
  } else if (h2 < 0.70) {
    // Sheer white curtains, drawn from one side.
    float f = 0.25 + 0.75 * h3;
    float covered = h4 < 0.5 ? smoothstep(f + du, f - du, u) : smoothstep(1.0 - f - du, 1.0 - f + du, u);
    inside = mix(room, vec3(0.50, 0.49, 0.45) * folds, covered * 0.82);
  } else if (h2 < 0.90) {
    // A pair of heavy curtains, partly open.
    vec3 cloth = h5 < 0.25 ? vec3(0.36, 0.28, 0.18)
      : h5 < 0.45 ? vec3(0.18, 0.21, 0.27)
      : h5 < 0.70 ? vec3(0.46, 0.42, 0.34)
      : h5 < 0.85 ? vec3(0.20, 0.13, 0.09)
      : vec3(0.27, 0.31, 0.25);
    float f = 0.30 + 0.70 * h3;
    float covered = smoothstep(f * 0.5 + du, f * 0.5 - du, u) + smoothstep(1.0 - f * 0.5 - du, 1.0 - f * 0.5 + du, u);
    inside = mix(room, cloth * folds, clamp(covered, 0.0, 1.0));
  } else {
    // A roller blind, lowered part way.
    float f = 0.2 + 0.8 * h3;
    inside = mix(room, vec3(0.46, 0.44, 0.40), step(1.0 - f, v));
  }
  // Two panes of float glass take a third of the light each way.
  inside *= 0.62;
  // What a window averages to: a room with a curtain over part of it.
  inside = mix(vec3(0.075, 0.071, 0.064), inside, detail);
#endif
  diffuseColor.rgb = diffuse * mix(solid, inside, elevGlass);
#ifdef ELEV_TINT_GLASS
  // A curtain wall's vertex colour is its coating, which is what it reflects.
  elevF0 = mix(vec3(0.04), tint, 0.30);
#elif defined( ELEV_OFFICE )
  elevF0 = vec3(0.10, 0.12, 0.13);
#endif
}
#endif
diffuseColor.a = 1.0;
`,iy=`
#include <lights_physical_fragment>
material.specularColor = mix(material.specularColor, elevF0, elevGlass);
material.specularColorBlended = mix(material.specularColorBlended, elevF0, elevGlass);
`,ry=`
#include <emissivemap_fragment>
totalEmissiveRadiance += elevEmit * elevGlass;
`,cy=`
#include <roughnessmap_fragment>
roughnessFactor = mix(mix(0.62, 0.90, elevPaint), 0.045, elevGlass);
`,uy=`
#include <normal_fragment_maps>
#ifdef USE_MAP
if (elevGlass > 0.0) {
  // Every pane is glazed a fraction of a degree off true, which is what makes
  // the sky in one window a different value from the sky in the next.
  float panes = max(1.0, floor(max(sampledDiffuseColor.b * 5.0, 0.4) / 0.85 + 0.5));
  float pane = floor(sampledDiffuseColor.r * panes);
  vec3 ps = vec3(floor(sampledDiffuseColor.a * 255.0 + 0.5), pane, floor(vMapUv.x) * 3.1 + floor(vMapUv.y) * 17.3);
  vec2 tilt = vec2(elevHash(ps + 5.0), elevHash(ps + 11.0)) - 0.5;
  normal = normalize(normal + elevGlass * vec3(tilt * 0.07, 0.0));
}
#endif
`;function fy(o,l,r){const c={};c.ELEV_SHOP="",o.defines={...o.defines??{},...c},o.onBeforeCompile=s=>{s.uniforms.uElevTileW={value:r},s.fragmentShader=s.fragmentShader.replace("void main() {",`${ly}
void main() {`).replace("#include <color_fragment>",sy).replace("#include <roughnessmap_fragment>",cy).replace("#include <lights_physical_fragment>",iy).replace("#include <emissivemap_fragment>",ry).replace("#include <normal_fragment_maps>",uy)},o.customProgramCacheKey=()=>`cn-elevation-${l}`,o.needsUpdate=!0}const hy=`
uniform sampler2D uFacadeTable;
uniform float uInteriorLight;
uniform float uInteriorMap;
uniform float uFacadeFlat;
varying vec3 vFacadeWorld;
flat varying float vWallKey;

vec4 fTex(int x, int row) { return texelFetch(uFacadeTable, ivec2(x, row), 0); }
float fU16(vec2 hl) { return (floor(hl.x * 255.0 + 0.5) * 256.0 + floor(hl.y * 255.0 + 0.5)) / 1000.0; }
int fByte(float v) { return int(v * 255.0 + 0.5); }

float fHash(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return fract((p.x + p.y) * p.z);
}
float fHash2(vec2 p) { return fHash(vec3(p, 7.13)); }
float fNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(fHash2(i), fHash2(i + vec2(1.0, 0.0)), f.x),
             mix(fHash2(i + vec2(0.0, 1.0)), fHash2(i + vec2(1.0, 1.0)), f.x), f.y);
}

// 1 inside [a, b], filtered over a pixel of width w.
float fBox(float x, float a, float b, float w) {
  return clamp((x - a) / w + 0.5, 0.0, 1.0) * clamp((b - x) / w + 0.5, 0.0, 1.0);
}
// Thin lines of half-width hw every 'period', filtered; fades to the lines'
// mean coverage once they are finer than a pixel.
float fLines(float x, float period, float hw, float w) {
  float d = abs(fract(x / period + 0.5) - 0.5) * period;
  float line = 1.0 - smoothstep(hw - w * 0.5, hw + w * 0.5, d);
  float mean = min(1.0, 2.0 * hw / period);
  return mix(line, mean, smoothstep(hw, hw * 4.0, w));
}

// A room behind a pane, traced from the glass.  Returns radiance.
// p: entry point (x along the room from its left, y above its floor),
// rd: ray in room space (x along, y up, z into the room), size: (w, h, d).
vec3 fRoom(vec2 p, vec3 rd, vec3 size, float seed, float office) {
  rd.z = max(rd.z, 1e-3);
  if (abs(rd.x) < 1e-4) rd.x = 1e-4;
  if (abs(rd.y) < 1e-4) rd.y = 1e-4;
  float tx = rd.x > 0.0 ? (size.x - p.x) / max(rd.x, 1e-4) : -p.x / min(rd.x, -1e-4);
  float ty = rd.y > 0.0 ? (size.y - p.y) / max(rd.y, 1e-4) : -p.y / min(rd.y, -1e-4);
  float tz = size.z / rd.z;
  float t = min(min(tx, ty), tz);
  vec3 hit = vec3(p, 0.0) + rd * t;

  float h1 = fHash(vec3(seed, 1.0, 3.0));
  float h2 = fHash(vec3(seed, 5.0, 7.0));
  float h3 = fHash(vec3(seed, 11.0, 13.0));
  vec3 wallC = h1 < 0.45 ? vec3(0.72, 0.70, 0.66)
    : h1 < 0.65 ? vec3(0.70, 0.64, 0.52)
    : h1 < 0.80 ? vec3(0.58, 0.64, 0.66)
    : h1 < 0.92 ? vec3(0.66, 0.66, 0.60)
    : vec3(0.52, 0.40, 0.30);
  vec3 floorC = h2 < 0.55 ? vec3(0.34, 0.22, 0.13) : h2 < 0.8 ? vec3(0.60, 0.58, 0.54) : vec3(0.42, 0.40, 0.38);
  vec3 c;
  if (t == tz) {
    c = wallC;
    // A door or a wardrobe on the back wall, and a picture.
    float door = fBox(hit.x, size.x * (0.15 + 0.5 * h3), size.x * (0.15 + 0.5 * h3) + 0.9, 0.02) * step(hit.y, 2.05);
    c = mix(c, office > 0.5 ? vec3(0.30) : vec3(0.40, 0.28, 0.18), door);
  } else if (t == ty) {
    if (rd.y < 0.0) {
      c = floorC * (0.9 + 0.1 * step(0.5, fract(hit.z / 0.15)));
    } else {
      c = vec3(0.80, 0.80, 0.78);
      if (office > 0.5) {
        // Ceiling tiles with light panels.
        c *= 0.85 + 0.15 * step(0.04, fract(hit.x / 0.6)) * step(0.04, fract(hit.z / 0.6));
      }
    }
  } else {
    c = wallC * 0.9;
  }
  // Furniture against the back wall: a sofa, a bed, a desk row, a cabinet.
  vec3 bmin = vec3(size.x * (0.1 + 0.2 * h2), 0.0, size.z - (office > 0.5 ? 1.4 : 0.9));
  vec3 bmax = vec3(bmin.x + size.x * (0.35 + 0.3 * h3), office > 0.5 ? 0.75 : 0.85 + 0.9 * step(0.7, h1), size.z);
  vec3 o = vec3(p, 0.0);
  vec3 inv = 1.0 / rd;
  vec3 t0 = (bmin - o) * inv;
  vec3 t1 = (bmax - o) * inv;
  vec3 tn = min(t0, t1);
  vec3 tf = max(t0, t1);
  float enter = max(max(tn.x, tn.y), tn.z);
  float leave = min(min(tf.x, tf.y), tf.z);
  if (enter > 0.0 && enter < leave && enter < t) {
    t = enter;
    hit = o + rd * t;
    vec3 cloth = vec3(fHash(vec3(seed, 17.0, 1.0)), fHash(vec3(seed, 19.0, 2.0)), fHash(vec3(seed, 23.0, 3.0)));
    c = office > 0.5 ? vec3(0.35, 0.34, 0.33) : mix(vec3(0.30), cloth, 0.5);
    c *= tn.y == enter ? 1.0 : 0.75;
  }
  // Daylight from the window falls off into the room; a lamp is on in some.
  float daylight = uInteriorLight * mix(1.0, 0.35, clamp(hit.z / size.z, 0.0, 1.0));
  float lamp = step(office > 0.5 ? 0.3 : 0.8, fHash(vec3(seed, 29.0, 31.0)));
  vec3 light = vec3(daylight) + lamp * uInteriorLight * vec3(1.1, 0.95, 0.75)
    * (1.0 - smoothstep(0.0, size.y * 1.6, length(hit - vec3(size.x * 0.5, size.y, size.z * 0.5))));
  vec3 radiance = c * light;
  // The lamp itself.
  if (t == ty && rd.y > 0.0) {
    float disc = 1.0 - smoothstep(0.18, 0.22, length(hit.xz - vec2(size.x * 0.5, size.z * 0.5)));
    radiance += lamp * disc * vec3(3.0, 2.7, 2.2);
  }
  return radiance;
}
`,dy=`
varying vec3 vFacadeWorld;
flat varying float vWallKey;
`,my=`
#include <worldpos_vertex>
// Object coordinates are city metres, independent of the camera and
// terrain scale. The signed plane distance is constant across a flat wall.
vWallKey = floor(dot(position.xz, normal.xz) * 2.0 + 0.5);
vFacadeWorld = (modelMatrix * vec4(transformed, 1.0)).xyz;
`,py=`
float fGlass = 0.0;
float fRough = 0.9;
vec3 fEmit = vec3(0.0);
vec3 fF0 = vec3(0.04);
vec2 fTilt = vec2(0.0);
{
  int row = fByte(vColor.a);
  vec3 tint = vColor.rgb;
  vec4 h0 = fTex(0, row);
  vec4 h1 = fTex(1, row);
  vec4 h2 = fTex(2, row);
  vec4 h3 = fTex(3, row);
  vec4 h4 = fTex(4, row);
  float W = max(fU16(h0.rg), 0.5);
  float H = max(h0.b * 255.0 / 50.0, 2.0);
  int n = fByte(h0.a);
  int skin = fByte(h1.r);
  float tileModule = h1.g * 255.0 / 100.0;
  int glassKind = fByte(h1.b);
  float grilles = h1.a * 255.0;
  vec3 frameC = h2.rgb;
  vec3 trimC = h3.rgb;
  int flags = fByte(h3.a);
  vec3 coatC = h4.rgb;
  float weather = h4.a;

  float U = vUv.x;
  float V = vUv.y;
  float k = floor(U / W);
  bool odd = mod(k, 2.0) > 0.5;
  float x = U - k * W;
  if (odd) x = W - x;
  float s = floor(V);
  float ml = (V - s) * H;
  // Metres of wall per pixel, across and up.
  float fw = max(fwidth(U), 1e-4);
  float fh = max(fwidth(V) * H, 1e-4);

  // The span under the fragment.
  int kind = 0;
  float x0 = 0.0;
  float x1 = W;
  float p0 = 0.0;
  float p1 = 0.0;
  int spanBits = 0;
  int spanIndex = 0;
  for (int i = 0; i < 20; i++) {
    if (i >= n || uFacadeFlat > 0.5) break;
    vec4 a = fTex(8 + 2 * i, row);
    float sx1 = fU16(a.ba);
    if (x < sx1 || i == n - 1) {
      vec4 b = fTex(9 + 2 * i, row);
      x0 = fU16(a.rg);
      x1 = sx1;
      kind = fByte(b.r);
      p0 = b.g * 255.0 / 100.0;
      p1 = b.b * 255.0 / 50.0;
      spanBits = fByte(b.a);
      spanIndex = i;
      break;
    }
  }
  int panes = spanBits - (spanBits / 16) * 16;
  int style = spanBits / 16;

  // --- the skin -------------------------------------------------------------
  vec2 wp = vec2(U, V * H);
  float blotch = fNoise(vFacadeWorld.xz * 0.31 + vFacadeWorld.y * 0.27) - 0.5;
  float fine = fNoise(wp * 2.7) - 0.5;
  float streak = max(0.0, fNoise(vec2(U * 9.0, V * H * 0.35)) - 0.45) / 0.55;
  // Patch repairs and fading leave the paint a few per cent off from bay to bay.
  float patchN = fNoise(vec2(U * 0.23 + vWallKey * 0.17, V * H * 0.11)) - 0.5;
  float paint = 0.86 * (1.0 + (0.06 + 0.08 * weather) * blotch + 0.03 * fine + 0.08 * patchN);
  paint *= 1.0 - (0.04 + 0.10 * weather) * streak * smoothstep(0.0, 0.9, ml / H + 0.2);
  vec3 skinC = tint * paint;
  float skinRough = 0.9;
  if (skin == 1) {
    // 面砖: small glazed tiles, a joint every module up and every 0.24 m across.
    float jointH = fLines(wp.y, max(tileModule, 0.04), 0.004, fh);
    float jointV = fLines(wp.x + 0.12 * mod(floor(wp.y / max(tileModule, 0.04)), 2.0), 0.24, 0.004, fw);
    float joint = max(jointH, jointV);
    vec2 cell = floor(vec2(wp.x / 0.24, wp.y / max(tileModule, 0.04)));
    float tile = 1.0 + 0.05 * (fHash2(cell) - 0.5) * (1.0 - smoothstep(0.02, 0.06, max(fw, fh)));
    skinC = mix(tint * paint * tile, vec3(0.55, 0.54, 0.52) * paint, joint * 0.6);
    skinRough = 0.5;
  } else if (skin == 2) {
    float m = max(tileModule, 0.3);
    float joint = max(fLines(wp.y, m, 0.005, fh), fLines(wp.x, m * 2.0, 0.005, fw));
    vec2 cell = floor(vec2(wp.x / (m * 2.0), wp.y / m));
    skinC = tint * paint * (1.0 + 0.06 * (fHash2(cell) - 0.5)) * (1.0 - 0.25 * joint);
    skinRough = 0.7;
  } else if (skin == 3) {
    // Running-bond brick in a pale mortar.
    float course = floor(wp.y / 0.0625);
    float bx = wp.x + 0.12 * mod(course, 2.0);
    float mortar = max(fLines(wp.y, 0.0625, 0.005, fh), fLines(bx, 0.24, 0.005, fw));
    float brick = 1.0 + 0.16 * (fHash2(vec2(floor(bx / 0.24), course)) - 0.5) * (1.0 - smoothstep(0.015, 0.05, max(fw, fh)));
    skinC = mix(tint * paint * brick, vec3(0.50, 0.48, 0.45), mortar * 0.7);
  } else if (skin == 4) {
    float joint = max(fLines(wp.y, 1.2, 0.006, fh), fLines(wp.x, 1.2, 0.006, fw));
    skinC = tint * paint * (1.0 - 0.3 * joint);
    skinRough = 0.45;
  } else if (skin == 5) {
    skinC = tint * 0.86 * (1.0 + 0.12 * blotch + 0.05 * fine)
      * (1.0 - (0.08 + 0.12 * weather) * streak);
  }
  // A band at every slab.
  if ((flags / 2) - (flags / 4) * 2 == 1) {
    float band = fBox(ml, -0.05, 0.22, fh) + fBox(ml, H - 0.02, H + 0.05, fh);
    skinC = mix(skinC, trimC * (1.0 - 0.3 * fBox(ml, -0.05, 0.02, fh)), clamp(band, 0.0, 1.0));
  }
  // Grime under the slab line, a soft shadow the projecting slab edge leaves.
  skinC *= 1.0 - 0.10 * fBox(ml, H - 0.12, H + 0.01, fh) * (0.5 + weather);

  vec3 colour = skinC;
  float rough = skinRough;

  // --- the openings --------------------------------------------------------
  // Opening rectangle, in the span's own x and in metres above the floor.
  float ox0 = x0;
  float ox1 = x1;
  float oy0 = 0.0;
  float oy1 = 0.0;
  float opening = 0.0;
  int sash = style;
  if (kind == 2) {
    oy0 = p0; oy1 = p1; opening = 1.0;
  } else if (kind == 3) {
    ox0 += 0.06; ox1 -= 0.06; oy0 = p0; oy1 = p1; opening = 1.0; panes = 3;
  } else if (kind == 4 || kind == 10) {
    ox0 += 0.3; ox1 -= 0.3; oy0 = 0.02; oy1 = p1; opening = 1.0;
    panes = int(clamp(floor((ox1 - ox0) / 0.9 + 0.5), 2.0, 6.0));
    sash = 0;
  } else if (kind == 6) {
    oy0 = p0; oy1 = p1; opening = 1.0; panes = 1; sash = 1;
  }
  bool surround = (flags - (flags / 2) * 2) == 1 && kind == 2;
  if (surround) { ox0 += 0.14; ox1 -= 0.14; }

  float glassCov = 0.0;
  float gu = 0.0;
  float gv = 0.0;
  float ow = max(ox1 - ox0, 0.1);
  float oh = max(oy1 - oy0, 0.1);
  if (kind == 1) {
    colour = trimC * (1.0 - 0.25 * (fBox(x, x0 - 0.1, x0 + 0.025, fw) + fBox(x, x1 - 0.025, x1 + 0.1, fw)));
    rough = 0.7;
  } else if (kind == 5) {
    // AC louvre screen.
    float screen = fBox(ml, p0, p1, fh) * fBox(x, x0, x1, fw);
    float slats = fLines(ml, 0.09, 0.022, fh);
    vec3 louvre = mix(trimC * 0.95, vec3(0.08), slats);
    louvre = mix(louvre, trimC, fBox(x, x0, x0 + 0.04, fw) + fBox(x, x1 - 0.04, x1, fw));
    colour = mix(colour, louvre, screen);
    rough = mix(rough, 0.6, screen);
  } else if (kind == 7) {
    // Curtain wall: mullions, transom at the spandrel, glass everywhere else.
    float m = max(p0, 0.6);
    float mull = max(fLines(x, m, 0.035, fw), fLines(ml, H, 0.035, fh));
    mull = max(mull, fLines(ml - p1, H * 4.0, 0.03, fh));
    glassCov = 1.0 - mull;
    gu = fract(x / m);
    gv = ml < p1 ? 0.0 : (ml - p1) / max(H - p1, 0.5);
    ow = m;
    oh = H - p1;
    colour = frameC;
    rough = 0.4;
  } else if (kind == 8) {
    float joint = max(fLines(ml, max(tileModule, 0.3), 0.005, fh), fBox(x, (x0 + x1) * 0.5 - 0.004, (x0 + x1) * 0.5 + 0.004, fw));
    colour = skinC * (1.0 - 0.2 * joint);
  } else if (kind == 9) {
    colour = skinC * (1.0 - 0.25 * fLines(ml, 1.2, 0.006, fh));
    rough = 0.45;
  }

  if (opening > 0.5) {
    float inOpen = fBox(x, ox0, ox1, fw) * fBox(ml, oy0, oy1, fh);
    float f = 0.055;
    float inGlass = fBox(x, ox0 + f, ox1 - f, fw) * fBox(ml, oy0 + f, oy1 - f, fh);
    float pw = (ow - 2.0 * f) / float(max(panes, 1));
    float gx = x - ox0 - f;
    float mull = panes > 1 ? fLines(gx, pw, 0.022, fw) * fBox(gx, pw * 0.5, ow - 2.0 * f - pw * 0.5, fw) : 0.0;
    float transom = 0.0;
    if (sash == 1 && oh > 1.5) transom = fBox(ml, oy1 - 0.55, oy1 - 0.51, fh);
    if (sash == 2) transom = fBox(ml, oy1 - 0.62, oy1 - 0.58, fh);
    if (sash == 0 && panes >= 2) mull = max(mull, fBox(gx, pw - 0.07, pw - 0.04, fw));
    float lattice = sash == 3 ? fLines(gx, 0.12, 0.012, fw) * 0.85 : 0.0;
    float glass = inGlass * (1.0 - mull) * (1.0 - transom);
    // Security grilles over the lowest storeys.
    float grille = 0.0;
    if (s < grilles) grille = max(fLines(gx, 0.11, 0.008, fw), fLines(ml, 0.55, 0.01, fh)) * inOpen;
    vec3 frameCol = mix(frameC, vec3(0.20, 0.18, 0.16), grille);
    colour = mix(colour, frameCol, clamp(inOpen - glass + grille * glass, 0.0, 1.0));
    rough = mix(rough, 0.45, inOpen);
    glassCov = glass * (1.0 - grille) * (1.0 - lattice);
    colour = mix(colour, trimC * 0.35, lattice * glass);
    gu = clamp((x - ox0) / ow, 0.0, 1.0);
    gv = clamp((ml - oy0) / oh, 0.0, 1.0);
    // The sill, its drip, and the shadowed head reveal.
    float sill = fBox(x, ox0 - 0.05, ox1 + 0.05, fw) * fBox(ml, oy0 - 0.06, oy0, fh);
    colour = mix(colour, trimC, sill * step(0.5, float(kind == 2)));
    float head = fBox(x, ox0, ox1, fw) * fBox(ml, oy1, oy1 + 0.09, fh);
    colour *= 1.0 - 0.32 * head;
    if (surround) {
      float ring = fBox(x, ox0 - 0.14, ox1 + 0.14, fw) * fBox(ml, oy0 - 0.16, oy1 + 0.18, fh) * (1.0 - inOpen);
      colour = mix(colour, trimC, ring);
    }
    if (kind == 4) {
      // Under the balcony above: the soffit's shadow on the door wall.
      colour *= 1.0 - 0.25 * fBox(ml, oy1 + 0.05, H + 0.01, fh);
    }
    if (kind == 10) {
      // A loggia: the whole span is a recess in shadow, its rail in front.
      float recess = fBox(x, x0, x1, fw) * fBox(ml, 0.0, H - 0.16, fh) * (1.0 - inOpen);
      colour = mix(colour, skinC * 0.42, recess);
      float rail = fBox(x, x0, x1, fw) * fBox(ml, 0.0, 1.1, fh);
      int railKind = style;
      vec3 railC = railKind == 0 ? skinC : railKind == 3 ? trimC : vec3(0.10, 0.13, 0.14);
      float railCov = railKind == 3 ? max(fLines(x, 0.12, 0.015, fw), fBox(ml, 1.02, 1.1, fh)) : 1.0;
      colour = mix(colour, railC, rail * railCov);
      glassCov *= 1.0 - rail * railCov;
      if (railKind == 1) { fGlass = rail; }
    }
  }

  // --- weathering ----------------------------------------------------------
  // What a photograph of any Chinese block shows and a clean render does not:
  // dirt washed down the wall in vertical streaks, darker under each sill where
  // the runoff leaves the drip, and a splash zone at the foot.  The strengths are
  // read off photographs of 1990s-2010s plaster and tile blocks: a streak takes
  // 10-30 % off the wall, a tear stain 15-35 %.  Each pattern averages to its
  // mean once it is finer than a pixel.
  {
    float wall = 1.0 - glassCov;
    float wfine = smoothstep(0.04, 0.2, fw);
    // Streak columns: a few per metre, each of its own strength, long up the wall.
    float colN = fNoise(vec2(U * 1.9 + float(row) * 3.7, V * H * 0.035));
    float colF = fNoise(vec2(U * 7.0, V * H * 0.12));
    float rain = smoothstep(0.42, 0.85, colN) * mix(0.55 + 0.45 * colF, 0.75, wfine);
    rain = mix(rain, 0.18, smoothstep(0.15, 0.6, fw));
    float tear = 0.0;
    if (opening > 0.5 && kind == 2) {
      // Under the sill, as far as the floor, fading as it runs.
      float drop = oy0 - 0.06 - ml;
      float run = smoothstep(0.0, 0.05, drop) * (1.0 - smoothstep(0.0, max(oy0 - 0.06, 0.3), drop));
      float drip = mix(0.35 + 0.65 * fNoise(vec2(x * 16.0, float(s) * 5.1)), 0.65, wfine);
      tear = fBox(x, ox0 - 0.04, ox1 + 0.04, fw) * run * drip;
    }
    // Splash zone: the bottom 0.6 m of the lowest storey.
    float splash = (s < 0.5 ? 1.0 - smoothstep(0.1, 0.6, ml) : 0.0);
    // Read against photographs of twenty-year-old render: half as strong again as it was.
    float dirt = (0.16 + 0.28 * weather) * rain + (0.24 + 0.30 * weather) * tear + 0.20 * splash;
    // Grime is brown-grey, so it takes more blue than red off the wall.
    colour *= vec3(1.0) - vec3(0.85, 0.92, 1.0) * clamp(dirt, 0.0, 0.6) * wall;
    // Repainted patches: a maintenance crew rolls a new coat on a rectangle of
    // wall, and the new coat never quite matches (a few % lighter or warmer,
    // with a straight edge). Cells ~4.5 m x 6 m, one in six repainted.
    vec2 rpC = vec2(U / 4.5 + float(row) * 1.7, V * H / 6.0);
    float rpH = fHash2(floor(rpC) + 11.0);
    vec2 rpF = fract(rpC);
    float rpIn = step(0.08, rpF.x) * step(rpF.x, 0.92) * step(0.1, rpF.y) * step(rpF.y, 0.9);
    float rp = step(0.84, rpH) * rpIn * wall * (1.0 - wfine * 0.6);
    colour *= mix(vec3(1.0), vec3(1.07, 1.05, 0.99) + (rpH - 0.92) * vec3(0.4, 0.2, -0.2), rp);
    // Efflorescence and rising damp: pale lime blooms low on the wall, a damp
    // darkening just above the pavement.
    float lowZone = (s < 0.5 ? 1.0 - smoothstep(0.4, 2.2, ml) : 0.0);
    float bloom = smoothstep(0.55, 0.8, fNoise(vec2(U * 2.3, ml * 3.1 + 7.0))) * lowZone * (0.4 + 0.6 * weather);
    colour = mix(colour, colour * 0.45 + vec3(0.5, 0.5, 0.47), bloom * 0.45 * wall * (1.0 - wfine * 0.5));
    colour *= 1.0 - 0.10 * lowZone * smoothstep(0.35, 0.65, fNoise(vec2(U * 0.8, 3.0))) * wall;
    // Wet / dirty paint is glossier than dry chalky render in streaks.
    rough = mix(rough, rough - 0.12, clamp(rain * 0.6, 0.0, 1.0) * wall);
  }

  // Derivatives must be evaluated before the per-window branch.
  vec3 dpx = dFdx(vFacadeWorld);
  vec3 dpy = dFdy(vFacadeWorld);
  vec3 increasingU = dpx * dFdx(U) + dpy * dFdy(U);

  // --- glass ----------------------------------------------------------------
  if (glassCov > 0.001) {
    float spandrel = kind == 7 && ml < p1 ? 1.0 : 0.0;
    float office = glassKind >= 2 ? 1.0 : 0.0;
    // Which window this is: the row, the span, the flat, the storey, and on a
    // curtain wall the tileModule.
    float cell = kind == 7 ? floor(U / max(p0, 0.6)) : 0.0;
    float seed = fHash(vec3(vWallKey * 0.317 + float(spanIndex) * 0.61, k * 3.1 + s * 17.3, cell * 0.73)) * 1000.0;
    float g2 = fHash(vec3(seed, 3.0, 4.0));
    float g3 = fHash(vec3(seed, 5.0, 6.0));
    float g4 = fHash(vec3(seed, 7.0, 8.0));
    float detail = 1.0 - smoothstep(0.03, 0.10, max(fw, fh));
    float far = smoothstep(0.08, 0.25, max(fw, fh));

    // Curtains in the plane of the glass, by window.
    float du = fw / ow * 1.5;
    float curtain = 0.0;
    vec3 curtainC = vec3(0.0);
    if (office > 0.5) {
      if (g2 < 0.45) {
        float f = 0.15 + 0.85 * g3;
        curtain = smoothstep(1.0 - f - 0.01, 1.0 - f + 0.01, gv);
        curtainC = vec3(0.45, 0.45, 0.43) * (0.8 + 0.2 * fLines(gv * oh, 0.05, 0.012, fh));
      }
    } else if (g2 < 0.30) {
      curtain = 0.0;
    } else if (g2 < 0.68) {
      float f = 0.25 + 0.75 * g3;
      curtain = 0.82 * (g4 < 0.5 ? 1.0 - smoothstep(f - du, f + du, gu) : smoothstep(1.0 - f - du, 1.0 - f + du, gu));
      curtainC = vec3(0.62, 0.60, 0.55);
    } else if (g2 < 0.9) {
      float f = 0.3 + 0.7 * g3;
      curtain = 1.0 - smoothstep(f * 0.5 - du, f * 0.5 + du, gu) + smoothstep(1.0 - f * 0.5 - du, 1.0 - f * 0.5 + du, gu);
      curtainC = g4 < 0.3 ? vec3(0.42, 0.33, 0.22) : g4 < 0.55 ? vec3(0.22, 0.26, 0.33) : g4 < 0.8 ? vec3(0.55, 0.50, 0.40) : vec3(0.26, 0.16, 0.12);
    } else {
      float f = 0.2 + 0.8 * g3;
      curtain = smoothstep(1.0 - f - 0.01, 1.0 - f + 0.01, gv);
      curtainC = vec3(0.56, 0.54, 0.50);
    }
    curtain = clamp(curtain, 0.0, 1.0);
    float folds = 1.0 - 0.12 * (1.0 - smoothstep(0.02, 0.05, fw)) * (0.5 - 0.5 * sin(gu * ow / 0.11 * 6.2831));
    vec3 curtainLit = curtainC * folds * uInteriorLight * 1.6;

    // The room: traced near, averaged far.
    vec3 room = vec3(0.0);
    vec3 roomMean = vec3(0.55, 0.52, 0.47) * uInteriorLight * 0.55;
    if (detail > 0.001 && uInteriorMap > 0.5 && spandrel < 0.5) {
      vec3 nV = normalize(vNormal) * (gl_FrontFacing ? 1.0 : -1.0);
      vec3 nW = normalize((vec4(nV, 0.0) * viewMatrix).xyz);
      vec3 tW = normalize(cross(vec3(0.0, 1.0, 0.0), nW));
      if (dot(tW, increasingU) < 0.0) tW = -tW;
      vec3 rdW = normalize(vFacadeWorld - cameraPosition);
      vec3 rd = vec3(dot(rdW, tW), rdW.y, -dot(rdW, nW));
      // The room spans the opening and a little more, centred on it, in
      // global U so mirrored flats need no special case.
      float uo0 = kind == 7 ? cell * max(p0, 0.6) : odd ? k * W + (W - ox1) : k * W + ox0;
      float roomW = max(ow + 1.4, office > 0.5 ? 4.0 : 3.0);
      float px = U - (uo0 + ow * 0.5) + roomW * 0.5;
      vec3 size = vec3(roomW, H - 0.15, office > 0.5 ? 7.0 : 4.2);
      room = fRoom(vec2(px, ml), rd, size, seed, office);
    }
    vec3 inside = mix(roomMean, room, detail);
    inside = mix(inside, curtainLit, curtain);
    if (spandrel > 0.5) inside = vec3(0.012);
    float transmit = office > 0.5 ? 0.45 : glassKind == 1 ? 0.6 : 0.8;
    vec3 glassTint = glassKind == 1 ? mix(vec3(1.0), coatC * 1.5, 0.5) : glassKind == 3 ? mix(vec3(1.0), coatC * 1.4, 0.6) : vec3(1.0);
    inside *= transmit * glassTint;
    inside = mix(inside, vec3(0.55, 0.52, 0.47) * uInteriorLight * 0.45 * transmit, far);

    // Drawn blinds stay legible beyond the distance at which fine
    // interior mapping fades. Offices share a blind colour per floor.
    float floorTone = fHash2(vec2(vWallKey,s));
    vec3 fabric = mix(vec3(0.17,0.19,0.20),vec3(0.41,0.35,0.27),
                      mix(g4,floorTone,office));
    inside = mix(inside,fabric*transmit,far*curtain*0.74*(1.0-spandrel));
    inside *= mix(0.56,1.34,g3);
    fEmit = inside * glassCov;
    fGlass = max(fGlass, glassCov);
    colour = mix(colour, vec3(0.0), glassCov);
    // Dirty glass: dust and rain-borne grime dry in vertical runs, the pane is
    // rougher and greyer there and reflects less crisply.
    float gDirt = smoothstep(0.45, 0.9, fNoise(vec2(U * 3.3 + seed, V * H * 0.05))) * (0.55 + 0.45 * fNoise(vec2(U * 11.0, V * H * 0.2)));
    gDirt = mix(gDirt, 0.25, smoothstep(0.1, 0.5, fw)) * (0.25 + 0.75 * weather);
    rough = mix(rough, mix(0.035, 0.34, gDirt), glassCov);
    colour += vec3(0.30, 0.29, 0.26) * gDirt * 0.35 * glassCov;
    fF0 = glassKind == 3 ? mix(vec3(0.04), coatC, 0.3) : glassKind == 2 ? vec3(0.10, 0.11, 0.12) : glassKind == 1 ? mix(vec3(0.05), coatC * 0.12, 0.5) : vec3(0.045);
    // Each pane is glazed a fraction of a degree off true.
    float pane = floor(gu * float(max(panes, 1)));
    fTilt = (vec2(fHash(vec3(seed, pane, 41.0)), fHash(vec3(seed, pane, 43.0))) - 0.5) * 0.06;
  }
  fRough = rough;
  // Recessed slab edges and dirt accumulated along the street plinth.
  float lip = 1.0-smoothstep(0.0,0.26+fh,max(0.0,H-ml));
  colour *= 1.0-0.24*lip*(1.0-smoothstep(0.12,0.55,fh));
  colour *= mix(0.60,1.0,smoothstep(0.0,1.35,V*H));
  diffuseColor.rgb = diffuse * colour;
  diffuseColor.a = 1.0;
}
`,vy=`
#include <roughnessmap_fragment>
roughnessFactor = fRough;
`,gy=`
#include <normal_fragment_maps>
normal = normalize(normal + fGlass * vec3(fTilt, 0.0));
`,yy=`
#include <lights_physical_fragment>
material.specularColor = mix(material.specularColor, fF0, fGlass);
material.specularColorBlended = mix(material.specularColorBlended, fF0, fGlass);
`,xy=`
#include <emissivemap_fragment>
totalEmissiveRadiance += fEmit;
#ifndef USE_ENVMAP
// A low-cost sky reflection for devices without a floating-point sky bake.
// The full renderer already gets this contribution from the environment.
vec3 toEye = normalize(vViewPosition);
vec3 ray = inverseTransformDirection(reflect(-toEye, normal), viewMatrix);
float grazing = pow(1.0 - clamp(dot(normal, toEye), 0.0, 1.0), 5.0);
vec3 horizon = mix(vec3(0.12, 0.11, 0.095), vec3(0.78, 0.86, 0.95),
                   smoothstep(-0.14, 0.16, ray.y));
vec3 skyLight = mix(horizon, vec3(0.22, 0.43, 0.76), smoothstep(0.05, 0.86, ray.y));
totalEmissiveRadiance += fGlass * mix(fF0, vec3(1.0), grazing) * skyLight;
#endif
`,Ap=.16;function wy(o){const l=new Xe({color:16777215,roughness:.9,metalness:0,envMapIntensity:1,vertexColors:!0});return l.defines={...l.defines??{},USE_UV:""},l.onBeforeCompile=r=>{r.uniforms.uFacadeTable={value:o},r.uniforms.uInteriorLight={value:Ap},r.uniforms.uFacadeFlat={value:new URLSearchParams(window.location.search).get("facade")==="flat"?1:0},r.uniforms.uInteriorMap={value:new URLSearchParams(window.location.search).get("interior")==="0"?0:1},r.vertexShader=r.vertexShader.replace("#include <common>",`#include <common>
${dy}`).replace("#include <worldpos_vertex>",my),r.fragmentShader=r.fragmentShader.replace("#include <common>",`#include <common>
${hy}`).replace("#include <color_fragment>",py).replace("#include <roughnessmap_fragment>",vy).replace("#include <normal_fragment_maps>",gy).replace("#include <lights_physical_fragment>",yy).replace("#include <emissivemap_fragment>",xy)},l.customProgramCacheKey=()=>"cn-facade",l}function by(o,l,r){const c=new ha(o,l,r,Qn);return c.colorSpace=Rh,c.magFilter=qs,c.minFilter=qs,c.generateMipmaps=!1,c.flipY=!1,c.needsUpdate=!0,c}function U1(o,l,r,c){o.defines={...o.defines??{},USE_UV:""},o.onBeforeCompile=f=>{f.uniforms.uRibPeriod={value:l},f.uniforms.uRibDepth={value:r},f.fragmentShader=f.fragmentShader.replace("#include <common>",`#include <common>
uniform float uRibPeriod;
uniform float uRibDepth;`).replace("#include <normal_fragment_maps>",`#include <normal_fragment_maps>
        {
          float t = vUv[${c}] / uRibPeriod;
          float w = fwidth(t);
          // A trapezoid: flat crown, sloping web, flat pan. The slope of the
          // profile is what tilts the normal.
          float f = fract(t);
          float slope = (smoothstep(0.15, 0.25, f) - smoothstep(0.55, 0.65, f)) * 2.0 - 1.0;
          float web = 1.0 - smoothstep(0.0, 0.08, abs(abs(f - 0.4) - 0.2));
          float tilt = slope * web * uRibDepth * (1.0 - smoothstep(0.25, 0.6, w));
          // The tangent along the UV axis, from screen derivatives.
          vec3 dp1 = dFdx(-vViewPosition);
          vec3 dp2 = dFdy(-vViewPosition);
          vec2 duv1 = dFdx(vUv);
          vec2 duv2 = dFdy(vUv);
          vec3 tangent = ${c===0?"dp1 * duv2.y - dp2 * duv1.y":"dp2 * duv1.x - dp1 * duv2.x"};
          float tl = length(tangent);
          if (tl > 1e-6) normal = normalize(normal + (tangent / tl) * tilt);
        }`)};const s=o.customProgramCacheKey.bind(o);o.customProgramCacheKey=()=>`${s()}|ribs${c}`,o.needsUpdate=!0}const My=`
varying vec3 vWxPos;
varying vec3 vWxNormal;
`,Sy=`
uniform float uWxStrength;
varying vec3 vWxPos;
varying vec3 vWxNormal;
float wxRain = 0.0;
float wxHash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yxz + 33.33);
  return fract((q.x + q.y) * q.z);
}
float wxNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(wxHash(i), wxHash(i + vec2(1.0, 0.0)), f.x),
             mix(wxHash(i + vec2(0.0, 1.0)), wxHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
`,Ty=`
#include <color_fragment>
{
  float wallness = 1.0 - smoothstep(0.35, 0.7, abs(vWxNormal.y));
  vec2 along = vec2(-vWxNormal.z, vWxNormal.x);
  along /= max(length(along), 1e-4);
  float u = dot(vWxPos.xz, along);
  float fw = max(fwidth(u), 1e-4);
  // How weathered this block is: a slow field across the city, so neighbours
  // differ but one building is of a piece.
  float weather = wxNoise(vWxPos.xz * 0.013);
  float colN = wxNoise(vec2(u * 1.9, vWxPos.y * 0.035));
  float colF = wxNoise(vec2(u * 7.0, vWxPos.y * 0.12));
  float rain = smoothstep(0.42, 0.85, colN) * mix(0.55 + 0.45 * colF, 0.75, smoothstep(0.04, 0.2, fw));
  rain = mix(rain, 0.18, smoothstep(0.15, 0.6, fw));
  float patchN = wxNoise(vec2(u * 0.23, vWxPos.y * 0.11)) - 0.5;
  diffuseColor.rgb *= 1.0 + 0.08 * patchN * wallness * uWxStrength;
  float dirt = clamp((0.10 + 0.20 * weather) * rain * uWxStrength, 0.0, 0.5) * wallness;
  diffuseColor.rgb *= vec3(1.0) - vec3(0.85, 0.92, 1.0) * dirt;
  // Repainted patches (a rectangle of newer coat, a few % lighter and warmer),
  // pale lime efflorescence and damp darkening low on the wall.
  vec2 rpC = vec2(u / 4.5, vWxPos.y / 6.0);
  float rpH = wxHash(floor(rpC) + 11.0);
  vec2 rpF = fract(rpC);
  float rpIn = step(0.08, rpF.x) * step(rpF.x, 0.92) * step(0.1, rpF.y) * step(rpF.y, 0.9);
  float rp = step(0.84, rpH) * rpIn * wallness * (1.0 - 0.6 * smoothstep(0.15, 0.6, fw)) * uWxStrength;
  diffuseColor.rgb *= mix(vec3(1.0), vec3(1.07, 1.05, 0.99) + (rpH - 0.92) * vec3(0.4, 0.2, -0.2), rp);
  float lowZone = 1.0 - smoothstep(0.4, 2.2, vWxPos.y);
  float bloom = smoothstep(0.55, 0.8, wxNoise(vec2(u * 2.3, vWxPos.y * 3.1 + 7.0))) * lowZone * (0.4 + 0.6 * weather);
  diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * 0.45 + vec3(0.5, 0.5, 0.47), bloom * 0.4 * wallness * uWxStrength * (1.0 - 0.5 * smoothstep(0.15, 0.6, fw)));
  diffuseColor.rgb *= 1.0 - 0.10 * lowZone * wallness * uWxStrength * smoothstep(0.35, 0.65, wxNoise(vec2(u * 0.8, 3.0)));
  wxRain = rain;
}
`;function Xn(o,l=1){const r=o.onBeforeCompile;o.onBeforeCompile=(s,f)=>{r?.call(o,s,f),s.uniforms.uWxStrength={value:l},s.vertexShader=s.vertexShader.replace("#include <common>",`#include <common>
${My}`).replace("#include <begin_vertex>",`#include <begin_vertex>
vWxPos = position;
vWxNormal = normal;`),s.fragmentShader=s.fragmentShader.replace("#include <common>",`#include <common>
${Sy}`).replace("#include <color_fragment>",Ty).replace("#include <roughnessmap_fragment>",`#include <roughnessmap_fragment>
roughnessFactor = clamp(roughnessFactor - 0.10 * wxRain * uWxStrength, 0.3, 1.0);`)};const c=o.customProgramCacheKey.bind(o);o.customProgramCacheKey=()=>`${c()}|weathered`,o.needsUpdate=!0}const Cy='"Microsoft YaHei","PingFang SC","Noto Sans CJK SC","Source Han Sans SC","WenQuanYi Zen Hei","Noto Sans SC",sans-serif',_y='"SimHei","Heiti SC","Microsoft YaHei","PingFang SC","Noto Sans CJK SC","WenQuanYi Zen Hei",sans-serif',zy='"SimSun","Songti SC","Noto Serif CJK SC","Source Han Serif SC","STSong","WenQuanYi Zen Hei",serif',Ay='"KaiTi","STKaiti","Kaiti SC","AR PL UKai CN","DFKai-SB","WenQuanYi Zen Hei",serif',Ey='"Microsoft YaHei UI","PingFang SC","HarmonyOS Sans SC","Noto Sans CJK SC","WenQuanYi Zen Hei",sans-serif',gu=[[800,Cy,0],[900,_y,.035],[700,zy,.02],[400,Ay,.045],[700,Ey,.02]],ll=o=>`#${o}`;function Ry(o){return{cols:+o[2],rows:+o[3],cw:+o[4],ch:+o[5]}}function du(o,l){if(typeof document>"u")return null;const r=document.createElement("canvas");return r.width=o,r.height=l,r.getContext("2d")}function Ny(o,l,r,c){return[...l].map(s=>o.measureText(s).width+r*c)}function Sh(o,l,r,c,s){const[f,h,v]=gu[s.font%gu.length];o.save(),o.font=`${f} ${s.size}px ${h}`,o.textBaseline="middle",o.textAlign="left";const m=[...l].length,d=s.gap??(m<=2?.28:m===3?.06:0),x=Ny(o,l,d,s.size),b=x.reduce((R,L)=>R+L,0)-d*s.size,T=b>s.maxW?s.maxW/b:1;o.translate(r,c),o.scale(T,1);let A=s.align==="left"?0:-b/2;if(s.shadow){o.fillStyle=s.shadow[2];let R=A;[...l].forEach((L,S)=>{o.fillText(L,R+s.shadow[0],s.shadow[1]),R+=x[S]})}s.glow&&(o.shadowColor=s.glow,o.shadowBlur=s.size*.25),o.lineJoin="round",[...l].forEach((R,L)=>{s.stroke&&s.strokeW&&(o.lineWidth=s.strokeW,o.strokeStyle=s.stroke,o.strokeText(R,A,0)),o.fillStyle=s.fill,o.fillText(R,A,0),v>0&&(o.lineWidth=s.size*v,o.strokeStyle=s.fill,o.strokeText(R,A,0)),A+=x[L]}),o.restore()}function Gc(o,l,r,c,s,f){o.beginPath(),o.moveTo(l+f,r),o.arcTo(l+c,r,l+c,r+s,f),o.arcTo(l+c,r+s,l,r+s,f),o.arcTo(l,r+s,l,r,f),o.arcTo(l,r,l+c,r,f),o.closePath()}function Dy(o,l,r,c,s,f,h,v){o.save(),o.translate(r,c),o.lineCap="round",o.lineJoin="round";const m=(d,x,b,T)=>{o.fillStyle=T,o.beginPath(),o.arc(d,x,b,0,Math.PI*2),o.fill()};switch(l){case 1:{m(0,s*.42,s*.58,f),m(0,-s*.3,s*.42,f),o.fillStyle=v,o.beginPath(),o.moveTo(-s*.36,-s*.55),o.lineTo(-s*.3,-s*.95),o.lineTo(-s*.1,-s*.7),o.lineTo(0,-s),o.lineTo(s*.1,-s*.7),o.lineTo(s*.3,-s*.95),o.lineTo(s*.36,-s*.55),o.closePath(),o.fill(),m(-s*.14,-s*.32,s*.06,h),m(s*.14,-s*.32,s*.06,h),o.fillStyle=h,o.fillRect(-s*.4,s*0,s*.8,s*.1);break}case 2:{o.strokeStyle=f,o.lineWidth=s*.4,o.beginPath(),o.moveTo(-s*.88,s*.85),o.bezierCurveTo(-s*.88,-s*1.1,-s*.02,-s*1.1,-s*.02,s*.3),o.moveTo(s*.88,s*.85),o.bezierCurveTo(s*.88,-s*1.1,s*.02,-s*1.1,s*.02,s*.3),o.stroke();break}case 3:{Gc(o,-s*.85,-s*.85,s*1.7,s*1.7,s*.3),o.fillStyle=f,o.fill(),o.fillStyle=v;for(let d=-2;d<=2;d++)o.fillRect(d*s*.3-s*.07,-s*.5,s*.14,s*1.1);o.fillRect(-s*.6,-s*.7,s*1.2,s*.16);break}case 4:{m(0,0,s,f),m(0,0,s*.84,v),m(0,0,s*.74,f),m(0,0,s*.66,v),o.fillStyle=f,o.beginPath();for(let d=0;d<10;d++){const x=-Math.PI/2+d*Math.PI/5,b=d%2===0?s*.5:s*.2;o.lineTo(Math.cos(x)*b,Math.sin(x)*b)}o.closePath(),o.fill();break}case 5:{m(0,s*.3,s*.62,f),o.strokeStyle=f,o.lineWidth=s*.14;for(const d of[-1,1])o.beginPath(),o.moveTo(d*s*.3,-s*.2),o.lineTo(d*s*.55,-s*.8),o.moveTo(d*s*.45,-s*.5),o.lineTo(d*s*.85,-s*.55),o.stroke();m(-s*.2,s*.25,s*.07,h),m(s*.2,s*.25,s*.07,h);break}case 6:{o.strokeStyle=f,o.lineWidth=s*.17;for(let d=1;d<=3;d++)o.beginPath(),o.arc(-s*.4,s*.5,s*.45*d,-Math.PI*.45,0),o.stroke();m(-s*.4,s*.5,s*.12,f);break}case 7:{o.strokeStyle=f,o.lineWidth=s*.2;for(const d of[-1,1])o.beginPath(),o.arc(d*s*.36,0,s*.52,0,Math.PI*2),o.stroke();break}case 8:{o.strokeStyle=f,o.lineWidth=s*.24,o.beginPath(),o.arc(0,0,s*.72,.35,Math.PI*2-.05),o.stroke(),o.fillStyle=v,o.fillRect(-s*.72,-s*.08,s*1.2,s*.17);break}case 9:{m(0,0,s,f),o.fillStyle=h,o.fillRect(-s*.36,-s*.36,s*.72,s*.72),o.fillStyle=f,o.fillRect(-s*.22,-s*.22,s*.44,s*.44),o.fillStyle=h,o.fillRect(-s*.1,-s*.1,s*.2,s*.2);break}case 10:{m(0,0,s,f),o.fillStyle=h,o.fillRect(-s*.5,-s*.5,s*1,s*.18),o.fillRect(-s*.09,-s*.5,s*.18,s*1),o.fillRect(-s*.5,s*.32,s*1,s*.18);break}case 11:{Gc(o,-s*.9,-s*.9,s*1.8,s*1.8,s*.28),o.fillStyle=f,o.fill(),o.strokeStyle=h,o.lineWidth=s*.16,o.strokeRect(-s*.45,-s*.45,s*.9,s*.9),o.fillStyle=h,o.fillRect(-s*.9,-s*.08,s*1.8,s*.16);break}case 12:{o.fillStyle=f,Gc(o,-s*.3,-s*.9,s*.6,s*1.8,s*.1),o.fill(),Gc(o,-s*.9,-s*.3,s*1.8,s*.6,s*.1),o.fill();break}case 13:{o.fillStyle=f,o.beginPath();for(let d=0;d<6;d++){const x=Math.PI/6+d*Math.PI/3;o.lineTo(Math.cos(x)*s*.95,Math.sin(x)*s*.95)}o.closePath(),o.fill(),o.fillStyle=h,o.fillRect(-s*.7,-s*.1,s*1.4,s*.2);break}case 14:{o.fillStyle=f,o.beginPath(),o.moveTo(-s*.9,s*.8),o.lineTo(0,-s*.85),o.lineTo(s*.9,s*.8),o.lineTo(s*.45,s*.8),o.lineTo(0,-s*.05),o.lineTo(-s*.45,s*.8),o.closePath(),o.fill();break}case 15:{o.fillStyle=f,o.beginPath(),o.moveTo(-s*.95,-s*.1),o.lineTo(-s*.5,-s*.35),o.lineTo(-s*.12,s*.25),o.lineTo(s*.7,-s*.8),o.lineTo(s*.95,-s*.7),o.lineTo(-s*.1,s*.85),o.closePath(),o.fill();break}case 16:{o.fillStyle=f,Gc(o,-s*.5,-s*.1,s*1,s*1,s*.2),o.fill(),o.fillRect(-s*.26,-s*.7,s*.52,s*.7),o.fillStyle=v,o.fillRect(-s*.32,-s*.9,s*.64,s*.2),o.fillStyle=h,o.fillRect(-s*.5,s*.2,s*1,s*.14);break}case 17:{o.fillStyle=f,o.beginPath(),o.arc(0,0,s*.85,0,Math.PI),o.closePath(),o.fill(),o.strokeStyle=f,o.lineWidth=s*.1;for(const d of[-1,0,1])o.beginPath(),o.moveTo(d*s*.4,-s*.1),o.bezierCurveTo(d*s*.4-s*.2,-s*.35,d*s*.4+s*.2,-s*.5,d*s*.4,-s*.8),o.stroke();break}case 18:{o.fillStyle=f,o.beginPath(),o.ellipse(0,s*.1,s*.95,s*.5,0,Math.PI,0),o.fill(),o.fillRect(-s*.9,s*.05,s*1.8,s*.28);break}case 19:{o.fillStyle=f,o.beginPath(),o.moveTo(-s*.8,s*.8),o.bezierCurveTo(-s*.9,-s*.6,s*.2,-s*1,s*.85,-s*.8),o.bezierCurveTo(s*.9,-s*0,s*.3,s*.8,-s*.8,s*.8),o.fill(),o.strokeStyle=h,o.lineWidth=s*.08,o.beginPath(),o.moveTo(-s*.7,s*.7),o.lineTo(s*.5,-s*.5),o.stroke();break}case 22:{o.fillStyle=f,o.beginPath(),o.moveTo(-s*.6,-s*.3),o.lineTo(s*.6,-s*.3),o.lineTo(s*.42,s*.9),o.lineTo(-s*.42,s*.9),o.closePath(),o.fill(),o.fillRect(-s*.7,-s*.5,s*1.4,s*.2),o.strokeStyle=f,o.lineWidth=s*.1,o.beginPath(),o.moveTo(s*.1,-s*.5),o.lineTo(s*.3,-s*1),o.stroke();break}case 23:{o.fillStyle=f,o.beginPath(),o.moveTo(0,-s*.9),o.lineTo(s*.7,0),o.lineTo(0,s*.9),o.lineTo(-s*.7,0),o.closePath(),o.fill(),o.fillStyle=h,o.beginPath(),o.moveTo(0,-s*.45),o.lineTo(s*.35,0),o.lineTo(0,s*.45),o.lineTo(-s*.35,0),o.closePath(),o.fill();break}}o.restore()}function ky(o,l,r,c,s,f){o.save(),o.translate(l,r),o.beginPath(),o.rect(0,0,c,s),o.clip();const h=ll(f.bg),v=ll(f.fg),m=ll(f.acc);o.fillStyle=h,o.fillRect(0,0,c,s);let d=c/2,x=c*.9,b=s*.5,T=s*.62;f.sub&&(b=s*.42,T=s*.5);const A=s*.84,R=s*.17,L=v;switch(f.style){case 1:{const j=o.createLinearGradient(0,0,0,s);j.addColorStop(0,"rgba(255,255,255,0.16)"),j.addColorStop(.5,"rgba(255,255,255,0.0)"),j.addColorStop(1,"rgba(0,0,0,0.12)"),o.fillStyle=j,o.fillRect(0,0,c,s),o.strokeStyle="rgba(200,205,210,0.9)",o.lineWidth=5,o.strokeRect(2.5,2.5,c-5,s-5),o.strokeStyle=m,o.globalAlpha=.7,o.lineWidth=2,o.strokeRect(9,9,c-18,s-18),o.globalAlpha=1;break}case 2:{o.fillStyle=m,o.globalAlpha=.9,o.fillRect(0,s*.8,c,s*.2),o.globalAlpha=1,T=f.sub?s*.56:s*.72,b=f.sub?s*.42:s*.46;break}case 3:{const j=s*.36,P=s*.62;f.mark,Dy(o,f.mark,P,s*.5,j,v,h,m),d=(P+j+c)/2+2,x=c-(P+j)-s*.28,T=f.sub?s*.46:s*.54,b=f.sub?s*.4:s*.5;break}case 5:{o.fillStyle="#101114",o.fillRect(0,0,c,s),o.strokeStyle=v,o.globalAlpha=.55,o.lineWidth=3,o.strokeRect(6,6,c-12,s-12),o.globalAlpha=1;break}case 6:{const j=f.mark===20?["#f07a1a","#00833e","#e03a2c"]:[ll(f.acc),"#1b8a43",ll(f.acc)],P=s*.075;j.forEach((k,_)=>{o.fillStyle=k,o.fillRect(0,_*P+2,c,P*.8),o.fillRect(0,s-(_+1)*P-2,c,P*.8)}),b=f.sub?s*.46:s*.5,T=f.sub?s*.4:s*.46;break}default:o.strokeStyle=m,o.globalAlpha=.55,o.lineWidth=2,o.strokeRect(6,6,c-12,s-12),o.globalAlpha=1}const S=f.style===2;Sh(o,f.text,d,b,{fill:v,size:T,font:f.font,maxW:x,stroke:S?m:void 0,strokeW:S?T*.09:0,shadow:S?[T*.045,T*.06,"rgba(0,0,0,0.55)"]:void 0,glow:f.style===5?v:void 0}),f.sub&&Sh(o,f.sub,d,A,{fill:L,size:R,font:0,maxW:x*.95,gap:.04}),o.restore()}function Uy(o,l,r,c,s,f){o.save(),o.translate(l,r),o.beginPath(),o.rect(0,0,c,s),o.clip(),o.fillStyle=ll(f.bg),o.fillRect(0,0,c,s),o.strokeStyle=ll(f.acc),o.globalAlpha=.8,o.lineWidth=3,o.strokeRect(8,8,c-16,s-16),o.globalAlpha=1;const h=[...f.text],v=h.length,m=Math.min(c*.62,(s-44)/v*.92),d=(s-44)/v;h.forEach((x,b)=>{Sh(o,x,c/2,22+d*(b+.5),{fill:ll(f.fg),size:m,font:f.font,maxW:c*.8,stroke:f.style===2?ll(f.acc):void 0,strokeW:f.style===2?m*.08:0})}),o.restore()}function Oy(o,l,r,c,s){const h=s.mark>0?120:0,v=h+[...s.name].length*100,m=(r-v)/2,d=ll(s.colour);if(o.save(),o.translate(0,l),s.mark>0){const T=m+50,A=c/2;o.fillStyle="rgba(0,0,0,0.55)",o.strokeStyle="rgba(0,0,0,0.55)",o.save(),o.translate(3,4),O1(o,s.mark,T,A,40,"rgba(0,0,0,0.55)"),o.restore(),O1(o,s.mark,T,A,40,d)}const[x,b]=gu[s.font%gu.length];o.font=`${x} 92px ${b}`,o.textBaseline="middle",o.textAlign="center",o.lineJoin="round",[...s.name].forEach((T,A)=>{const R=m+h+100*(A+.5),L=c/2+2;o.fillStyle="rgba(0,0,0,0.5)",o.fillText(T,R+4,L+5),o.lineWidth=6,o.strokeStyle="rgba(20,22,26,0.75)",o.strokeText(T,R,L),o.fillStyle=d,o.fillText(T,R,L),s.style===1&&(o.lineWidth=2,o.strokeStyle="rgba(255,255,255,0.35)",o.strokeText(T,R,L))}),o.restore()}function O1(o,l,r,c,s,f){switch(o.save(),o.translate(r,c),o.fillStyle=f,o.strokeStyle=f,o.lineWidth=s*.28,o.lineJoin="round",l){case 1:o.beginPath(),o.arc(0,0,s*.85,0,Math.PI*2),o.stroke(),o.beginPath(),o.arc(0,0,s*.3,0,Math.PI*2),o.fill();break;case 2:o.beginPath(),o.moveTo(0,-s),o.lineTo(s*.8,0),o.lineTo(0,s),o.lineTo(-s*.8,0),o.closePath(),o.fill();break;case 3:o.beginPath(),o.moveTo(0,-s*.95),o.lineTo(s*.95,s*.8),o.lineTo(-s*.95,s*.8),o.closePath(),o.fill();break;case 4:o.beginPath();for(let h=0;h<6;h++){const v=h*Math.PI/3;o.lineTo(Math.cos(v)*s,Math.sin(v)*s)}o.closePath(),o.stroke();break;case 5:o.beginPath(),o.moveTo(-s,s*.2),o.bezierCurveTo(-s*.5,-s*.9,0,s*.9,s*.5,-s*.2),o.lineTo(s,-s*.5),o.stroke();break;default:o.strokeRect(-s*.8,-s*.8,s*1.6,s*1.6),o.fillRect(-s*.3,-s*.3,s*.6,s*.6)}o.restore()}function By(){const l=du(128,128);if(!l)return null;const r=l.createImageData(128,128),c=[[200,28,36],[244,244,240],[34,74,166],[244,244,240]];for(let f=0;f<128;f++)for(let h=0;h<128;h++){const v=(h+f)%128/128*c.length,m=Math.floor(v)%c.length,d=v-Math.floor(v),x=(m+1)%c.length,b=d>.94?(d-.94)/.06:0,T=(f*128+h)*4;for(let A=0;A<3;A++)r.data[T+A]=c[m][A]*(1-b)+c[x][A]*b;r.data[T+3]=255}l.putImageData(r,0,0);const s=new Mu(l.canvas);return s.wrapS=Ea,s.wrapT=Ea,s.colorSpace=yo,s.flipY=!1,s.anisotropy=4,s}function rh(o){const l=new Mu(o.canvas);return l.colorSpace=yo,l.flipY=!1,l.generateMipmaps=!0,l.minFilter=tl,l.magFilter=sa,l.anisotropy=8,l.needsUpdate=!0,l}function Hy(o){if(typeof document>"u")return null;const l=new TextDecoder("utf-8").decode(o).replace(/\0+$/,""),r={},c=[],s=[],f=[];for(const A of l.split(`
`)){if(!A)continue;const R=A.split("	");switch(R[0]){case"SHEET":r[R[1]]=Ry(R);break;case"B":c.push({cell:+R[1],bays:+R[2],style:+R[3],font:+R[4],bg:R[5],fg:R[6],acc:R[7],mark:+R[8],text:R[9],sub:R[10]??""});break;case"V":s.push({cell:+R[1],style:+R[2],font:+R[3],bg:R[4],fg:R[5],acc:R[6],text:R[7]});break;case"C":f.push({cell:+R[1],style:+R[2],font:+R[3],colour:R[4],mark:+R[5],name:R[6]});break}}const h=r.board,v=r.vert,m=r.crown;if(!h||!v||!m)return null;const d=du(h.cols*h.cw,h.rows*h.ch),x=du(v.cols*v.cw,v.rows*v.ch),b=du(m.cw,m.rows*m.ch),T=By();if(!d||!x||!b||!T)return null;for(const A of c)ky(d,A.cell%h.cols*h.cw,Math.floor(A.cell/h.cols)*h.ch,h.cw*A.bays,h.ch,A);for(const A of s)Uy(x,A.cell%v.cols*v.cw,Math.floor(A.cell/v.cols)*v.ch,v.cw,v.ch,A);for(const A of f)Oy(b,A.cell*m.ch,m.cw,m.ch,A);return{board:rh(d),vert:rh(x),crown:rh(b),pole:T}}function ts(o){if(typeof o!="string")return new Uint8Array(o.buffer,o.byteOffset,o.byteLength);const r=atob(o),c=new Uint8Array(r.length);for(let s=0;s<r.length;s+=1)c[s]=r.charCodeAt(s);return c}function mu(o,l){if(o instanceof Float32Array){if(o.length!==l)throw new Error(`buffer is ${o.length} floats, expected ${l}`);return o}const r=ts(o);if(r.length!==l*4)throw new Error(`buffer is ${r.length} bytes, expected ${l*4}`);const c=r.slice();return new Float32Array(c.buffer,0,l)}function Ly(o,l){if(o instanceof Uint32Array){if(o.length!==l)throw new Error(`index buffer is ${o.length} entries, expected ${l}`);return o}const r=ts(o);if(r.length!==l*4)throw new Error(`index buffer is ${r.length} bytes, expected ${l*4}`);const c=r.slice();return new Uint32Array(c.buffer,0,l)}const jy=[16722456,16757760,1638234],Fy=[2755080,2761224,666134],qy=24,Or=new Map;function Gy(o){const l=ts(o.data);let r=2166136261;const c=Math.max(1,Math.floor(l.length/257));for(let s=0;s<l.length;s+=c)r=Math.imul(r^l[s],16777619);return`${o.name}|${o.width}x${o.height}|${l.length}|${(r>>>0).toString(36)}`}function Vy(o,l=64){const r=new Map;for(const N of o)r.set(N.name,N);const c=[],s=[],f=[],h=new Map,v=new Map,m=new Set,d=new Set,x=new Map,b=new Map,T=N=>{const se=v.get(N);if(se)return se;const ne=r.get(N);if(!ne)return null;const U=Gy(ne),K=Or.get(U);if(K)return K.refs+=1,f.push(U),h.set(N,U),v.set(N,K.texture),K.texture;const B=new ha(ts(ne.data),ne.width,ne.height,Qn);B.wrapS=Ea,B.wrapT=Ea,B.anisotropy=as.anisotropy,B.magFilter=sa,B.minFilter=tl,B.generateMipmaps=!0,B.colorSpace=yo,B.flipY=!1;const ee=N.startsWith("facade/")||N.startsWith("cnshop/");return B.repeat.set(1/ne.tileWidthM,ee?1:1/ne.tileHeightM),B.needsUpdate=!0,v.set(N,B),Or.set(U,{texture:B,refs:1}),f.push(U),h.set(N,U),B},A=[],R=(N,se)=>{const ne=r.get(N);if(!ne?.hasNormalSource)return null;const U=`${N}#normal`,K=v.get(U);if(K)return K;const B=T(N);if(!B)return null;const ee=`${h.get(N)}#normal#${se}`,be=Or.get(ee);if(be)return be.refs+=1,f.push(ee),v.set(U,be.texture),be.texture;const{width:C,height:Q}=ne,me=new Uint8Array(C*Q*4);for(let Ee=0;Ee<me.length;Ee+=4)me[Ee]=128,me[Ee+1]=128,me[Ee+2]=255,me[Ee+3]=255;const F=new ha(me,C,Q,Qn);F.wrapS=Ea,F.wrapT=Ea,F.flipY=!1,F.anisotropy=as.anisotropy,F.minFilter=tl,F.generateMipmaps=!0,F.repeat.copy(B.repeat),F.needsUpdate=!0,v.set(U,F),Or.set(ee,{texture:F,refs:1}),f.push(ee);let pe=null;A.push(()=>{const Ee=B.image.data;let ke=255,ue=0;for(let I=3;I<Ee.length;I+=4)ke=Math.min(ke,Ee[I]),ue=Math.max(ue,Ee[I]);const Ke=ue-ke>8;pe=new Float32Array(C*Q);for(let I=0;I<pe.length;I+=1){const De=I*4;pe[I]=Ke?Ee[De+3]/255:(Ee[De]*.2126+Ee[De+1]*.7152+Ee[De+2]*.0722)/255}});const ve=4;for(let Ee=0;Ee<ve;Ee+=1)A.push(()=>{const ke=pe;for(let ue=Math.floor(Q*Ee/ve);ue<Math.floor(Q*(Ee+1)/ve);ue+=1){const Ke=(ue+Q-1)%Q*C,I=ue*C,De=(ue+1)%Q*C;for(let E=0;E<C;E+=1){const Pe=(E+C-1)%C,Je=(E+1)%C,tt=(ke[I+Pe]-ke[I+Je])*se,Ct=(ke[Ke+E]-ke[De+E])*se,Ft=1/Math.sqrt(tt*tt+Ct*Ct+1),It=(I+E)*4;me[It]=(tt*Ft*.5+.5)*255,me[It+1]=(Ct*Ft*.5+.5)*255,me[It+2]=(Ft*.5+.5)*255,me[It+3]=255}}Ee===ve-1&&(F.needsUpdate=!0,pe=null)});return F},L=(N,se)=>(x.set(N,se),c.push(se),se),S=(N,se,ne)=>L(N,new Xe({color:ne,...se})),j=T("ground/asphalt");Ri(S("asphalt",{map:j??void 0,normalMap:R("ground/asphalt",2.4)??void 0,roughness:.88,metalness:0},j?16777215:6578782),"asphalt"),Ri(S("asphalt.repair",{map:j??void 0,roughness:.96,polygonOffset:!0,polygonOffsetFactor:-1,polygonOffsetUnits:-1},j?new Lt(1.16,1.13,1.09):6447716),"asphalt"),S("utility.cover",{roughness:.66,metalness:.36},4736834),S("asphalt.pavement",{roughness:.95},7302246);const P=T("ground/paving");Ri(S("sidewalk",{map:P??void 0,normalMap:R("ground/paving",1.6)??void 0,roughness:.9},P?16777215:7237224),"paving"),Ri(S("parcel.paving",{map:P??void 0,roughness:.92},16777215),"paving"),ih(S("parcel.yard",{roughness:.93},9209724),al.yard),ih(S("parcel.lot",{roughness:.9},6447196),al.asphaltLot),ih(S("parcel.parking",{roughness:.9},7302505),al.carParkBase),S("kerb",{roughness:.86,polygonOffset:!0,polygonOffsetFactor:0,polygonOffsetUnits:-2},9341826),S("tactile.guide",{map:T("tactile/guide")??void 0,normalMap:R("tactile/guide",2)??void 0,roughness:.8},16777215),S("tactile.warn",{map:T("tactile/warn")??void 0,normalMap:R("tactile/warn",2)??void 0,roughness:.8,polygonOffset:!0,polygonOffsetFactor:0,polygonOffsetUnits:-2},16777215);const k={polygonOffset:!0,polygonOffsetFactor:0,polygonOffsetUnits:-2};S("treepit.edge",{roughness:.78,...k},10591894),S("treepit.grate",{roughness:.6,metalness:.25,...k},4539967),S("treepit.gravel",{roughness:1,...k},12170409),S("treepit.planter",{roughness:.35,metalness:.05},4935248);const _=T("ground/grass");Ri(S("block.ground",{map:P??void 0,roughness:.94,polygonOffset:!0,polygonOffsetFactor:2,polygonOffsetUnits:2},P?12434357:9013120),"paving");for(const N of["parcel.green","median.plant"])b2(Ri(S(N,{map:_??void 0,normalMap:R("ground/grass",1.2)??void 0,roughness:.95},_?16777215:3029538),"grass"));{const N=S("water",{roughness:.2,metalness:0,envMapIntensity:.45,vertexColors:!0},16777215),se={value:0};N.userData.uTime=se,N.onBeforeCompile=ne=>{ne.uniforms.uWaterTime=se,ne.vertexShader=ne.vertexShader.replace("#include <common>",`#include <common>
varying vec2 vWaterP;`).replace("#include <begin_vertex>",`#include <begin_vertex>
vWaterP = position.xz;`),ne.fragmentShader=ne.fragmentShader.replace("#include <common>",`#include <common>
varying vec2 vWaterP;
uniform float uWaterTime;
float waterHash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float waterNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(waterHash(i), waterHash(i + vec2(1.0, 0.0)), f.x),
             mix(waterHash(i + vec2(0.0, 1.0)), waterHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
// One travelling wave's slope, faded out once its phase aliases.
vec2 waterWave(vec2 p, vec2 dir, float k, float speed, float amp) {
  float phase = dot(p, dir) * k + uWaterTime * speed;
  float fw = max(abs(dFdx(phase)), abs(dFdy(phase)));
  float keep = 1.0 - smoothstep(0.7, 2.4, fw);
  return dir * (cos(phase) * amp * keep);
}`).replace("#include <roughnessmap_fragment>",`#include <roughnessmap_fragment>
float waterDist = length(vViewPosition);
roughnessFactor = clamp(roughnessFactor + smoothstep(60.0, 700.0, waterDist) * 0.22, 0.0, 1.0);`).replace("#include <normal_fragment_maps>",`#include <normal_fragment_maps>
{
  vec2 p = vWaterP;
  // Warp the lookup with low-frequency noise so no wave front is a straight,
  // grid-aligned line and the pattern does not repeat.
  p += 3.5 * (vec2(waterNoise(p * 0.031 + 3.1), waterNoise(p * 0.029 - 7.7)) - 0.5);
  vec2 g = vec2(0.0);
  g += waterWave(p, vec2(0.80, 0.60), 0.31, 0.62, 0.85);
  g += waterWave(p, vec2(-0.50, 0.86), 0.57, -0.83, 0.70);
  g += waterWave(p, vec2(0.96, -0.28), 0.93, 1.07, 0.48);
  g += waterWave(p, vec2(-0.31, -0.95), 1.61, -1.31, 0.30);
  g += waterWave(p, vec2(0.62, -0.78), 2.70, 1.67, 0.16);
  float far = 1.0 - smoothstep(120.0, 900.0, waterDist);
  vec3 gw = vec3(g.x, 0.0, g.y) * 0.032 * (0.25 + 0.75 * far);
  normal = normalize(normal - normalize(mat3(viewMatrix) * gw) * length(gw));
}`)}}Xn(S("bank.earth",{roughness:.96,side:it,vertexColors:!0},16777215),.5);const $=T("foliage/hedge");for(const N of["hedge","hedge.clipped"])S(N,{map:$??void 0,normalMap:R("foliage/hedge",2.6)??void 0,roughness:.88,flatShading:!1},$?16777215:2771487);Xn(S("garden.stone",{roughness:.94},12367269),.43),S("garden.spot",{roughness:.48,metalness:.6,vertexColors:!0},16777215),S("garden.metal",{roughness:.28,metalness:.63,vertexColors:!0},16777215);for(const N of["red","pink","yellow"]){const se=T(`flowers/${N}`);S(`flowers/${N}`,{map:se??void 0,normalMap:R(`flowers/${N}`,1.8)??void 0,roughness:.8},se?16777215:9054752)}S("barrier.concrete",{roughness:.9},10131598),S("rail.steel",{roughness:.42,metalness:.75,envMapIntensity:.9},9409688),Xn(S("bridge.concrete",{roughness:.88},9934223),.55),Xn(S("viaduct.concrete",{roughness:.86,vertexColors:!0},16777215),.7),S("viaduct.glass",{roughness:.12,metalness:.1,transparent:!0,opacity:.42,depthWrite:!1,side:it,envMapIntensity:1.2},7317922),S("viaduct.planter",{roughness:.9,vertexColors:!0},16777215),Xn(S("bridge.stone",{roughness:.76,side:it,vertexColors:!0},16777215),.55),S("quay.stone",{map:P??void 0,normalMap:R("ground/paving",1.4)??void 0,roughness:.9,side:it,vertexColors:!0},P?15920354:12893360);{const N=new Xe({color:15660274,roughness:1,metalness:0,transparent:!0,opacity:.2,depthWrite:!1,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2});L("water.foam",N)}S("bridge.steel",{roughness:.3,metalness:0,side:it,vertexColors:!0},16777215),S("wire",{roughness:.55,metalness:.3,side:it},1316378),S("rail.ballast",{roughness:1},8091503),S("rail.sleeper",{roughness:.9},10197135),S("rail.platform",{roughness:.88,side:it},11841960),S("station.wall",{roughness:.85},13486527),S("station.roof",{roughness:.6,metalness:.2,side:it},13883096),S("station.glass",{roughness:.1,metalness:.1,envMapIntensity:1.2},5666956),S("train.body",{roughness:.32,metalness:.3,side:it,vertexColors:!0},16777215),S("train.glass",{roughness:.08,metalness:.1,side:it,envMapIntensity:1.3},1384231),S("train.stripe",{roughness:.4,side:it},2051994),L("road.wear",new Ra({transparent:!0,depthWrite:!1,side:it,vertexShader:`varying vec2 vTrack;
      void main(){vTrack=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.0);}`,fragmentShader:`varying vec2 vTrack;
      void main(){
        float d=abs(abs(vTrack.x-0.5)-0.30);
        float fade=smoothstep(0.0,0.18,min(vTrack.y,1.0-vTrack.y));
        float wear=(1.0-smoothstep(0.0,0.19,d))*fade;
        gl_FragColor=vec4(vec3(0.015),0.135*wear);
        #include <colorspace_fragment>
      }`}));const Z=(N,se,ne,U=!1)=>L(N,new Xe({color:ne?16777215:se,map:ne??void 0,alphaTest:U?.5:0,transparent:!1,roughness:.45,metalness:0,emissive:new Lt(ne?0:se).multiplyScalar(.06),polygonOffset:!0,polygonOffsetFactor:-4,polygonOffsetUnits:-4,envMapIntensity:.5}));Z("marking.white",15263452,null),Z("marking.yellow",14197788,null);for(const N of["marking.crosswalk","marking.dashed-3-5","marking.dashed-6-9"])Z(N,15263452,T(N.replace(".","/")),!0);const le=T("roof");S("roof",{map:le??void 0,normalMap:R("roof",1.4)??void 0,roughness:.94},le?16777215:6973538);for(const N of["wheat","rice","rapeseed","corn","vegetables","fallow","orchard"])for(let se=0;se<3;se+=1){const ne=`field/${N}.${se}`;b.set(ne,()=>{const U=T(ne);for(S(ne,{map:U??void 0,normalMap:R(ne,1.6)??void 0,roughness:.96},U?16777215:7039546);A.length>0;)A.shift()()})}S("field.ridge",{roughness:1},7035455);for(const[N,se,ne]of[["roof.tile",.82,0],["roof.terracotta",.78,0],["roof.steel",.45,.35]]){const U=T(N);S(N,{map:U??void 0,normalMap:R(N,2)??void 0,roughness:se,metalness:ne},U?16777215:5917252)}for(let N=0;N<qy;N+=1){const se=`facade/${N.toString().padStart(2,"0")}`,ne=T(se),U=N>=8&&N<=15;if(S(se,{map:ne??void 0,roughness:U?.28:.85,metalness:U?.1:0,envMapIntensity:U?1.25:.5,vertexColors:!0},ne?16777215:11052188),U||Xn(x.get(se)),U){const K=x.get(se);K.onBeforeCompile=B=>{B.vertexShader=B.vertexShader.replace("#include <common>",`#include <common>
varying vec3 vGlassW;`).replace("#include <begin_vertex>",`#include <begin_vertex>
vGlassW = (modelMatrix * vec4(transformed, 1.0)).xyz;`),B.fragmentShader=B.fragmentShader.replace("#include <common>",`#include <common>
varying vec3 vGlassW;`).replace("#include <emissivemap_fragment>",`#include <emissivemap_fragment>
{
  float lum = dot(diffuseColor.rgb, vec3(0.3, 0.55, 0.15));
  float glassMask = smoothstep(0.012, 0.03, lum) * (1.0 - smoothstep(0.12, 0.3, lum));
  float floorId = floor(vGlassW.y / 3.6);
  float h1 = fract(sin(floorId * 12.9898 + floor((vGlassW.x + vGlassW.z) / 27.0) * 78.233) * 43758.5453);
  float h2 = fract(sin(dot(vec2(floorId, floor((vGlassW.x + vGlassW.z) / 3.9)), vec2(127.1, 311.7))) * 43758.5453);
  float variation = 0.72 + 0.34 * h1 + 0.16 * h2;
  float sky = 0.75 + 0.5 * smoothstep(0.0, 140.0, vGlassW.y);
  vec3 tint = pow(vColor.rgb, vec3(1.6));
  float fres = pow(1.0 - clamp(abs(dot(normalize(vViewPosition), normal)), 0.0, 1.0), 2.5);
  totalEmissiveRadiance += vec3(0.78, 0.82, 0.86) * tint * glassMask * variation * sky * (0.13 + 0.30 * fres);
}`)},K.needsUpdate=!0}}const W=r.get("cnfacade/table");if(W){const N=by(ts(W.data),W.width,W.height);s.push(N),L("cnfacade",wy(N))}for(const N of o){if(!N.name.startsWith("cnshop/"))continue;const se=S(N.name,{map:T(N.name)??void 0,roughness:.85,metalness:0,vertexColors:!0},16777215);fy(se,"shop",N.tileWidthM)}Xn(S("cnres.paint",{roughness:.9,vertexColors:!0},16777215)),Xn(S("cnres.trim",{roughness:.6},14342869),.6),S("cnres.glass",{roughness:.06,metalness:0,envMapIntensity:1.4},11123910),S("solar.tubes",{roughness:.18,metalness:.2,envMapIntensity:1},1712944);for(const N of["shop","lobby","home"])S(`ground/${N}`,{map:T(`ground/${N}`)??void 0,roughness:.72},16777215);L("sign/shop",new Xe({map:T("sign/shop")??void 0,roughness:.4,emissiveMap:T("sign/shop")??void 0,emissive:16777215,emissiveIntensity:.55}));{const N=r.get("sign/manifest"),se=N?Hy(ts(N.data)):null;if(se){s.push(se.board,se.vert,se.crown,se.pole),L("sign/board",new Xe({map:se.board,roughness:.45,emissiveMap:se.board,emissive:16777215,emissiveIntensity:.22})),L("sign/vert",new Xe({map:se.vert,roughness:.5,emissiveMap:se.vert,emissive:16777215,emissiveIntensity:.22,side:it})),L("sign/crown",new Xe({map:se.crown,alphaTest:.4,roughness:.35,metalness:.3,emissiveMap:se.crown,emissive:16777215,emissiveIntensity:.3}));const ne=L("sign/pole",new Xe({map:se.pole,roughness:.25,emissiveMap:se.pole,emissive:16777215,emissiveIntensity:.35}));ne.userData.poleMap=se.pole}else for(const ne of["sign/board","sign/vert","sign/crown","sign/pole"])S(ne,{roughness:.6},13617856)}Xn(S("trim.light",{roughness:.72},9341052),.6),S("trim.dark",{roughness:.45,metalness:.2},2764596),S("balcony.slab",{roughness:.82},8288880),Xn(S("metal.ac",{roughness:.5,metalness:.05},12105390),.5),S("awning",{roughness:.55},1844780),Xn(S("wall.render",{roughness:.88},10262154));const J=S("metal.clad",{roughness:.42,metalness:.3,vertexColors:!0},16777215);U1(J,.25,.55,0),Xn(J,.5),U1(S("metal.door",{roughness:.5,metalness:.35},9409430),.11,.6,1),S("roof.skylight",{roughness:.3,metalness:0,emissive:2764592},13226966),S("pole.concrete",{roughness:.9},8420468),S("steel",{roughness:.38,metalness:.72,envMapIntensity:.9},10133670);for(const N of["furniture/lamp","furniture/lamp.double"])S(N,{roughness:.42,metalness:.35,vertexColors:!0},16777215);S("furniture/lamp.deco",{roughness:.42,metalness:.55},2896179),S("furniture/lamp.globe",{roughness:.2,emissive:16773592,emissiveIntensity:.12},15855592),S("furniture/lantern",{roughness:.65,emissive:3802628,emissiveIntensity:.4},11804184),S("furniture/pole",{roughness:.9},8420468),S("furniture/bollard",{roughness:.5,metalness:.2},12106934),S("furniture/railing",{roughness:.45,metalness:.5},11054512),S("furniture/shelter",{roughness:.55,metalness:.25},7238778),S("furniture/sign.guide",{roughness:.45},1002646),S("furniture/sign.crossing",{roughness:.45},1002646),S("furniture/sign.roundabout",{roughness:.45},1002646),S("furniture/sign.glyph",{roughness:.4},15921902),S("signal.body",{roughness:.55,metalness:.35},1711649),Ri(S("asphalt.cycle",{map:j??void 0,roughness:.96,polygonOffset:!0,polygonOffsetFactor:0,polygonOffsetUnits:-2},j?new Lt(1.16,1.14,1.1):7104868),"asphalt"),S("furniture/bin",{roughness:.6,metalness:.05},10133666),S("furniture/kiosk",{roughness:.5,metalness:.2},9080982),S("furniture/gantry.steel",{roughness:.42,metalness:.7,envMapIntensity:.9},9607328),S("furniture/gantry.board",{roughness:.4,metalness:.1},1002646);for(const[N,se]of J2())L(N,se);ay(S("bark",{roughness:.95,vertexColors:!0},16777215));const ye=(N,se)=>{const ne=T(se);return L(N,new Xe({map:ne??void 0,alphaTest:ne?.42:0,side:it,vertexColors:!0,roughness:.86,metalness:0,emissive:1451023}))};ye("leaf","vegetation/leaf");const Me=T("vegetation/tuft");L("tuft",new Xe({map:Me??void 0,alphaTest:Me?.45:0,side:it,vertexColors:!0,roughness:.92}));const G=[];for(let N=0;N<3;N+=1){const se=new js(.17,10,8),ne=new Xe({color:Fy[N],emissive:jy[N],emissiveIntensity:3.2,roughness:.25});ne.onBeforeCompile=K=>{K.fragmentShader=K.fragmentShader.replace("#include <color_fragment>",`#ifdef USE_COLOR
 totalEmissiveRadiance *= vColor.r;
#endif`)},c.push(ne);const U=new Pa(se,ne,Math.max(1,l));U.count=0,U.frustumCulled=!1,G.push(U)}return{get(N){const se=b.get(N);se&&!x.has(N)&&(b.delete(N),se());const ne=x.get(N);if(ne)return ne;const U=N.indexOf("~");if(U>=0)return this.get(N.slice(0,U)+N.slice(U).replace(/^~\d+/,""));const K=N.indexOf("#");if(K>0){const ee=N.slice(0,K).split("/"),be=N.slice(K+1),C=ee.length>=2?ee[1]:"";if(be==="leaf"&&T(`vegetation/leaf/${C}`))return ye(N,`vegetation/leaf/${C}`);if(be==="mass")return L(N,new Xe({color:16777215,roughness:1,metalness:0,vertexColors:!0,emissive:1451023,emissiveIntensity:.5,alphaHash:!0,opacity:1}));if(be==="bark")return L(N,new Xe({color:16777215,roughness:.95,metalness:0,flatShading:!0,vertexColors:!0}))}m.add(N);const B=new zn({color:16711935});return c.push(B),x.set(N,B),B},textures:s,lamps:G,missing:m,uvMismatch:d,pending:A,dispose(){for(const N of c)N.dispose();for(const N of s)N.dispose();for(const N of f){const se=Or.get(N);se&&(se.refs-=1,se.refs<=0&&(se.texture.dispose(),Or.delete(N)))}f.length=0;for(const N of G)N.dispose(),N.geometry.dispose()}}}function Ky(o){const l=o.find(c=>c.name.startsWith("vegetation/leaf"));if(!l)return null;const r=new ha(ts(l.data),l.width,l.height,Qn);return r.magFilter=sa,r.minFilter=sa,r.generateMipmaps=!1,r.needsUpdate=!0,r}function Py(o){if(typeof o!="string")return o.byteLength;const l=o.endsWith("==")?2:o.endsWith("=")?1:0;return Math.floor(o.length*3/4)-l}function*Yy(o,l){const r=mu(o.positions,o.vertexCount*3);yield;let c;if(o.normalsSnorm){const v=ts(o.normals),m=new Int8Array(v.buffer,v.byteOffset,o.vertexCount*3);c=new Float32Array(o.vertexCount*3);for(let d=0;d<c.length;d+=1)c[d]=Math.max(-1,m[d]/127)}else c=mu(o.normals,o.vertexCount*3);yield;const s=o.colors?ts(o.colors):null;let f=null;if(o.uvs){const v=o.vertexCount*2,m=Py(o.uvs);Math.abs(m-v*4)>2?l.add(`${o.material}: ${o.vertexCount} verts need ${v*4} B of UV, got ${m} B`):f=mu(o.uvs,v),yield}const h=Ly(o.indices,o.triangleCount*3);return yield,{positions:r,normals:c,uvs:f,colors:s,indices:h}}function B1(o,l){const r=new $t;if(r.setAttribute("position",new Qt(o.positions,3)),l.alphaCutout&&(l.material==="tuft"||l.material.startsWith("leaf"))&&r.setAttribute("aLeafCard",new Qt(new Float32Array(o.positions.length/3).fill(1),1)),r.setAttribute("normal",new Qt(o.normals,3)),o.colors&&r.setAttribute("color",new Qt(o.colors,4,!0)),!o.colors&&(l.material==="furniture/lamp"||l.material==="furniture/lamp.double")){const c=new Lt(7633276),s=new Float32Array(o.positions.length);for(let f=0;f<s.length;f+=3)c.toArray(s,f);r.setAttribute("color",new Qt(s,3))}return o.uvs&&r.setAttribute("uv",new Qt(o.uvs,2)),r.setIndex(new Qt(o.indices,1)),r.computeBoundingSphere(),r.computeBoundingBox(),r}function*Wy(o,l){const{positions:r,indices:c}=o,s=c.length/3,f=new Map;for(let d=0;d<s;d+=1){const x=c[d*3]*3,b=c[d*3+1]*3,T=c[d*3+2]*3,A=Math.floor((r[x]+r[b]+r[T])/(3*l)),R=Math.floor((r[x+2]+r[b+2]+r[T+2])/(3*l)),L=(A+2048)*4096+(R+2048);let S=f.get(L);S||(S=[],f.set(L,S)),S.push(d),(d&65535)===65535&&(yield)}if(yield,f.size<=1)return[o];const h=r.length/3,v=new Int32Array(h).fill(-1),m=[];for(const d of f.values()){const x=[],b=new Uint32Array(d.length*3);let T=0;for(const P of d)for(let k=0;k<3;k+=1){const _=c[P*3+k];let $=v[_];$<0&&($=x.length,v[_]=$,x.push(_)),b[T]=$,T+=1}const A=x.length,R=new Float32Array(A*3),L=new Float32Array(A*3),S=o.uvs?new Float32Array(A*2):null,j=o.colors?new Uint8Array(A*4):null;for(let P=0;P<A;P+=1){const k=x[P];R[P*3]=r[k*3],R[P*3+1]=r[k*3+1],R[P*3+2]=r[k*3+2],L[P*3]=o.normals[k*3],L[P*3+1]=o.normals[k*3+1],L[P*3+2]=o.normals[k*3+2],S&&o.uvs&&(S[P*2]=o.uvs[k*2],S[P*2+1]=o.uvs[k*2+1]),j&&o.colors&&(j[P*4]=o.colors[k*4],j[P*4+1]=o.colors[k*4+1],j[P*4+2]=o.colors[k*4+2],j[P*4+3]=o.colors[k*4+3])}for(let P=0;P<A;P+=1)v[x[P]]=-1;m.push({positions:R,normals:L,uvs:S,colors:j,indices:b}),yield}return m}function Xy(o,l){const r=o.boundingBox??new Eh().setFromBufferAttribute(o.attributes.position),c=r.getCenter(new ot),s=r.getSize(new ot),f=new eg(.5,1);f.scale(s.x,s.y,s.z),f.translate(c.x,c.y,c.z);const h=f.attributes.position.count;if(l.uvs&&f.setAttribute("uv",new Qt(new Float32Array(h*2),2)),l.colors){let v=0,m=0,d=0;const x=l.colors.length/4,b=Math.max(1,Math.floor(x/512));let T=0;for(let L=0;L<x;L+=b)v+=l.colors[L*4],m+=l.colors[L*4+1],d+=l.colors[L*4+2],T+=1;const A=[Math.round(v/T),Math.round(m/T),Math.round(d/T)],R=new Uint8Array(h*4);for(let L=0;L<h;L+=1)R[L*4]=A[0],R[L*4+1]=A[1],R[L*4+2]=A[2],R[L*4+3]=255;f.setAttribute("color",new Qt(R,4,!0))}return f.computeBoundingSphere(),f.computeBoundingBox(),f}const Zy=new Set(["water","bank.earth","quay.stone"]),Ep=-20;let H1=null;function Qy(){return H1??=new Ra({vertexShader:"void main() { gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); gl_Position.z = gl_Position.w; }",fragmentShader:"void main() { gl_FragColor = vec4(0.0); }",colorWrite:!1,depthWrite:!0,depthTest:!0,depthFunc:tg,side:it}),H1}function Iy(o,l){const r=new In,c=new Lt;for(const s of o.lamps)s.count=0,s.userData.litCount=0;for(const[s,f]of l.signals.entries()){const h=l.traffic.aspects[s]??0;for(const v of f.lamps){const m=o.lamps[v.aspect];if(!m||m.count>=m.instanceMatrix.count)throw new Error(`Invalid signal lens or insufficient capacity for ${f.id}, aspect ${v.aspect}`);const d=v.aspect===h;m.setMatrixAt(m.count,r.makeTranslation(...v.position)),m.setColorAt(m.count,c.setScalar(d?1:0)),m.count+=1,d&&(m.userData.litCount+=1)}}for(const s of o.lamps)s.instanceMatrix.needsUpdate=!0,s.instanceColor&&(s.instanceColor.needsUpdate=!0)}function Jy(o,l,r={}){const c=new Aa;c.name="city";const s=[],f=[],h=new Map,v=new Map,m=[],d=[],x=r.chunkCellM??0,b=r.chunkMinTriangles??6e3;let T=!1,A=!1,R=0;const L=()=>{for(const k of f)k.dispose();for(const k of s)k.dispose();c.clear()},S={group:c,materials:l,instanced:h,prototypes:v,lamps:l.lamps,vehicleCount:o.traffic.agents.length,statics:m,lodSets:d,dispose:L};function*j(){const k=new Map;for(const Z of o.instances)k.set(Z.key,{count:Z.count,floats:mu(Z.data,Z.count*10)}),yield;for(;l.pending.length>0;)l.pending.shift()(),yield;const _=new $v,$=new Lt;for(const Z of o.meshes){if(R+=1,!Z.vertexCount||!Z.triangleCount)continue;const le=yield*Yy(Z,l.uvMismatch),W=l.get(Z.material),J=Z.instanceOf;if(J){const Me=k.get(J);if(!Me){l.missing.add(`instance-list:${J}`);continue}const G=B1(le,Z);s.push(G);const N=new Pa(G,W,Math.max(1,Me.count));N.name=`${J}`,N.count=Me.count,N.castShadow=Z.castShadow,N.receiveShadow=Z.receiveShadow;const se=Z.material.includes("#")?Z.material.split("#")[1]:"";N.userData.part=se;const ne=!!W.vertexColors||J.startsWith("car/"),U=Me.floats,B=r.lod===!0?new Float32Array(Me.count*4):null,ee=G.boundingSphere,be=4096;for(let C=0;C<Me.count;C+=be){const Q=Math.min(Me.count,C+be);for(let me=C;me<Q;me+=1){const F=me*10;if(_.position.set(U[F],U[F+1],U[F+2]),_.rotation.set(0,U[F+3],0),_.scale.set(U[F+4],U[F+5],U[F+6]),_.updateMatrix(),N.setMatrixAt(me,_.matrix),ne&&($.setRGB(U[F+7],U[F+8],U[F+9]),N.setColorAt(me,$)),B){const pe=Math.max(U[F+4],U[F+5],U[F+6]);B[me*4]=U[F]+ee.center.x*U[F+4],B[me*4+1]=U[F+1]+ee.center.y*U[F+5],B[me*4+2]=U[F+2]+ee.center.z*U[F+6],B[me*4+3]=ee.radius*pe}}Q<Me.count&&(yield)}if(N.instanceMatrix.needsUpdate=!0,N.instanceColor&&(N.instanceColor.needsUpdate=!0),N.computeBoundingSphere(),N.computeBoundingBox(),h.set(J,N),v.set(J,{geometry:G,material:W}),f.push(N),c.add(N),B){let C=null;if(se==="mass"){const Q=Xy(G,le);s.push(Q),C=new Pa(Q,W,Math.max(1,Me.count)),C.name=`${J}#far`,C.count=0,C.castShadow=!1,C.receiveShadow=Z.receiveShadow,C.visible=!1,f.push(C),c.add(C)}d.push({mesh:N,key:J,part:se,count:Me.count,matrices:N.instanceMatrix.array.slice(0,Me.count*16),colors:N.instanceColor?N.instanceColor.array.slice(0,Me.count*3):null,bounds:B,far:C})}yield;continue}const ye=x>0&&Z.triangleCount>=b?yield*Wy(le,x):[le];for(const Me of ye){const G=B1(Me,Z),N=new mt(G,W);if(N.name=Z.material,(Z.material==="road.wear"||Z.material==="asphalt.repair")&&(N.userData.noOcclusion=!0),N.castShadow=Z.castShadow,N.receiveShadow=Z.receiveShadow,s.push(G),m.push(N),c.add(N),Zy.has(Z.material)){const se=new mt(G,Qy());se.name="river.mask",se.renderOrder=Ep+5,se.frustumCulled=N.frustumCulled,c.add(se)}yield}}}const P=j();return{handles:S,get done(){return T},get progress(){return T?1:Math.min(.99,R/Math.max(1,o.meshes.length))},step(k){if(T||A)return T;const _=performance.now()+k;for(;;){if(P.next().done)return T=!0,!0;if(performance.now()>=_)return!1}},cancel(){A||T||(A=!0,P.return(void 0),L())}}}K2();function Rp(o){let l=0,r=null,c=null,s=null,f=!1,h=0;return{get layer(){return s},get done(){return s!==null},get progress(){return s?1:l===0?0:.05+.9*(c?.progress??0)},step(v){if(s||f)return s!==null;const m=performance.now(),d=m+v;if(l===0){let b=0;for(const T of o.signals)b+=T.lamps.length;r=Vy(o.textures,b),Ka("cityMaterialsMs",performance.now()-m),l=1,c=Jy(o,r,{chunkCellM:320,chunkMinTriangles:8e3,lod:!0})}l===1&&c&&c.step(Math.max(0,d-performance.now()))&&(l=2),l===2&&c&&r&&(s=$y(o,r,c.handles));const x=performance.now()-m;return h+=x,Ka("cityBuildSliceMaxMs",x),Ka("cityBuildCpuMs",h),s!==null},cancel(){f||s||(f=!0,c?.cancel(),r?.dispose())}}}function $y(o,l,r){const c=[],s=new Aa;s.name="city-layer",s.add(r.group),Iy(r,o),s.add(...r.lamps);const f=Z2(r,o);f&&s.add(f.group);const h=r.statics.filter(R=>R.name==="parcel.green"),v=as.grassShells&&h.length>0?new T2(h,l.get("parcel.green")):null,m=new p2(r),d=new In,x=new In,b=new ag,T=new ot,A=new ot;return{group:s,scene:o,problems:c,update(R,L=0,S){const j=l.get("water").userData.uTime;j&&(j.value=R);const P=l.get("sign/pole").userData?.poleMap;if(P&&(P.offset.y=-(R/3%1)),!S)return!1;S.updateMatrixWorld(),d.copy(s.matrixWorld).invert(),T.setFromMatrixPosition(S.matrixWorld).applyMatrix4(d),S.getWorldDirection(A).transformDirection(d),x.copy(S.matrixWorld).invert(),x.premultiply(S.projectionMatrix).multiply(s.matrixWorld),b.setFromProjectionMatrix(x);let k=m.update(T,A,b,L);return v?.update(T),f&&(f.setCasting(L<Ya.shadowTrees),k=f.update(T,6)||k),k},lodStats(){return{hiddenStatics:m.hiddenStatics,instances:m.keptInstances}},dispose(){s.removeFromParent(),f?.dispose(),v?.dispose(),r.dispose(),l.dispose()}}}const Oi={name:"CopyShader",uniforms:{tDiffuse:{value:null},opacity:{value:1}},vertexShader:`

		varying vec2 vUv;

		void main() {

			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		uniform float opacity;

		uniform sampler2D tDiffuse;

		varying vec2 vUv;

		void main() {

			vec4 texel = texture2D( tDiffuse, vUv );
			gl_FragColor = opacity * texel;


		}`};class Hi{constructor(){this.isPass=!0,this.enabled=!0,this.needsSwap=!0,this.clear=!1,this.renderToScreen=!1}setSize(){}render(){console.error("THREE.Pass: .render() must be implemented in derived pass.")}dispose(){}}const e3=new xh(-1,1,1,-1,0,1);class t3 extends $t{constructor(){super(),this.setAttribute("position",new ct([-1,3,0,-1,-1,0,3,-1,0],3)),this.setAttribute("uv",new ct([0,2,0,0,2,0],2))}}const a3=new t3;class Su{constructor(l){this._mesh=new mt(a3,l)}dispose(){this._mesh.geometry.dispose()}render(l){l.render(this._mesh,e3)}get material(){return this._mesh.material}set material(l){this._mesh.material=l}}class Bh extends Hi{constructor(l,r="tDiffuse"){super(),this.textureID=r,this.uniforms=null,this.material=null,l instanceof Ra?(this.uniforms=l.uniforms,this.material=l):l&&(this.uniforms=ol.clone(l.uniforms),this.material=new Ra({name:l.name!==void 0?l.name:"unspecified",defines:Object.assign({},l.defines),uniforms:this.uniforms,vertexShader:l.vertexShader,fragmentShader:l.fragmentShader})),this._fsQuad=new Su(this.material)}render(l,r,c){this.uniforms[this.textureID]&&(this.uniforms[this.textureID].value=c.texture),this._fsQuad.material=this.material,this.renderToScreen?(l.setRenderTarget(null),this._fsQuad.render(l)):(l.setRenderTarget(r),this.clear&&l.clear(l.autoClearColor,l.autoClearDepth,l.autoClearStencil),this._fsQuad.render(l))}dispose(){this.material.dispose(),this._fsQuad.dispose()}}class L1 extends Hi{constructor(l,r){super(),this.scene=l,this.camera=r,this.clear=!0,this.needsSwap=!1,this.inverse=!1}render(l,r,c){const s=l.getContext(),f=l.state;f.buffers.color.setMask(!1),f.buffers.depth.setMask(!1),f.buffers.color.setLocked(!0),f.buffers.depth.setLocked(!0);let h,v;this.inverse?(h=0,v=1):(h=1,v=0),f.buffers.stencil.setTest(!0),f.buffers.stencil.setOp(s.REPLACE,s.REPLACE,s.REPLACE),f.buffers.stencil.setFunc(s.ALWAYS,h,4294967295),f.buffers.stencil.setClear(v),f.buffers.stencil.setLocked(!0),l.setRenderTarget(c),this.clear&&l.clear(),l.render(this.scene,this.camera),l.setRenderTarget(r),this.clear&&l.clear(),l.render(this.scene,this.camera),f.buffers.color.setLocked(!1),f.buffers.depth.setLocked(!1),f.buffers.color.setMask(!0),f.buffers.depth.setMask(!0),f.buffers.stencil.setLocked(!1),f.buffers.stencil.setFunc(s.EQUAL,1,4294967295),f.buffers.stencil.setOp(s.KEEP,s.KEEP,s.KEEP),f.buffers.stencil.setLocked(!0)}}class n3 extends Hi{constructor(){super(),this.needsSwap=!1}render(l){l.state.buffers.stencil.setLocked(!1),l.state.buffers.stencil.setTest(!1)}}class o3{constructor(l,r){if(this.renderer=l,this._pixelRatio=l.getPixelRatio(),r===void 0){const c=l.getSize(new Zt);this._width=c.width,this._height=c.height,r=new Fs(this._width*this._pixelRatio,this._height*this._pixelRatio,{type:il}),r.texture.name="EffectComposer.rt1"}else this._width=r.width,this._height=r.height;this.renderTarget1=r,this.renderTarget2=r.clone(),this.renderTarget2.texture.name="EffectComposer.rt2",this.writeBuffer=this.renderTarget1,this.readBuffer=this.renderTarget2,this.renderToScreen=!0,this.passes=[],this.copyPass=new Bh(Oi),this.copyPass.material.blending=Xl,this.timer=new ng}swapBuffers(){const l=this.readBuffer;this.readBuffer=this.writeBuffer,this.writeBuffer=l}addPass(l){this.passes.push(l),l.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}insertPass(l,r){this.passes.splice(r,0,l),l.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}removePass(l){const r=this.passes.indexOf(l);r!==-1&&this.passes.splice(r,1)}isLastEnabledPass(l){for(let r=l+1;r<this.passes.length;r++)if(this.passes[r].enabled)return!1;return!0}render(l){this.timer.update(),l===void 0&&(l=this.timer.getDelta());const r=this.renderer.getRenderTarget();let c=!1;for(let s=0,f=this.passes.length;s<f;s++){const h=this.passes[s];if(h.enabled!==!1){if(h.renderToScreen=this.renderToScreen&&this.isLastEnabledPass(s),h.render(this.renderer,this.writeBuffer,this.readBuffer,l,c),h.needsSwap){if(c){const v=this.renderer.getContext(),m=this.renderer.state.buffers.stencil;m.setFunc(v.NOTEQUAL,1,4294967295),this.copyPass.render(this.renderer,this.writeBuffer,this.readBuffer,l),m.setFunc(v.EQUAL,1,4294967295)}this.swapBuffers()}L1!==void 0&&(h instanceof L1?c=!0:h instanceof n3&&(c=!1))}}this.renderer.setRenderTarget(r)}reset(l){if(l===void 0){const r=this.renderer.getSize(new Zt);this._pixelRatio=this.renderer.getPixelRatio(),this._width=r.width,this._height=r.height,l=this.renderTarget1.clone(),l.setSize(this._width*this._pixelRatio,this._height*this._pixelRatio)}this.renderTarget1.dispose(),this.renderTarget2.dispose(),this.renderTarget1=l,this.renderTarget2=l.clone(),this.writeBuffer=this.renderTarget1,this.readBuffer=this.renderTarget2}setSize(l,r){this._width=l,this._height=r;const c=this._width*this._pixelRatio,s=this._height*this._pixelRatio;this.renderTarget1.setSize(c,s),this.renderTarget2.setSize(c,s);for(let f=0;f<this.passes.length;f++)this.passes[f].setSize(c,s)}setPixelRatio(l){this._pixelRatio=l,this.setSize(this._width,this._height)}dispose(){this.renderTarget1.dispose(),this.renderTarget2.dispose(),this.copyPass.dispose()}}const eu={defines:{PERSPECTIVE_CAMERA:1,SAMPLES:16,NORMAL_VECTOR_TYPE:1,DEPTH_SWIZZLING:"x",SCREEN_SPACE_RADIUS:0,SCREEN_SPACE_RADIUS_SCALE:100,SCENE_CLIP_BOX:0},uniforms:{tNormal:{value:null},tDepth:{value:null},tNoise:{value:null},resolution:{value:new Zt},cameraNear:{value:null},cameraFar:{value:null},cameraProjectionMatrix:{value:new In},cameraProjectionMatrixInverse:{value:new In},cameraWorldMatrix:{value:new In},radius:{value:.25},distanceExponent:{value:1},thickness:{value:1},distanceFallOff:{value:1},scale:{value:1},sceneBoxMin:{value:new ot(-1,-1,-1)},sceneBoxMax:{value:new ot(1,1,1)}},vertexShader:`

		varying vec2 vUv;

		void main() {
			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
		}`,fragmentShader:`
		varying vec2 vUv;
		uniform highp sampler2D tNormal;
		uniform highp sampler2D tDepth;
		uniform sampler2D tNoise;
		uniform vec2 resolution;
		uniform float cameraNear;
		uniform float cameraFar;
		uniform mat4 cameraProjectionMatrix;
		uniform mat4 cameraProjectionMatrixInverse;
		uniform mat4 cameraWorldMatrix;
		uniform float radius;
		uniform float distanceExponent;
		uniform float thickness;
		uniform float distanceFallOff;
		uniform float scale;
		#if SCENE_CLIP_BOX == 1
			uniform vec3 sceneBoxMin;
			uniform vec3 sceneBoxMax;
		#endif

		#include <common>
		#include <packing>

		#ifndef FRAGMENT_OUTPUT
		#define FRAGMENT_OUTPUT vec4(vec3(ao), 1.)
		#endif

		vec3 getViewPosition( const in vec2 screenPosition, const in float depth ) {
			#ifdef USE_REVERSED_DEPTH_BUFFER
				vec4 clipSpacePosition = vec4( vec2( screenPosition ) * 2.0 - 1.0, depth, 1.0 );
			#else
				vec4 clipSpacePosition = vec4( vec3( screenPosition, depth ) * 2.0 - 1.0, 1.0 );
			#endif
			vec4 viewSpacePosition = cameraProjectionMatrixInverse * clipSpacePosition;
			return viewSpacePosition.xyz / viewSpacePosition.w;
		}

		float getDepth(const vec2 uv) {
			return textureLod(tDepth, uv.xy, 0.0).DEPTH_SWIZZLING;
		}

		float fetchDepth(const ivec2 uv) {
			return texelFetch(tDepth, uv.xy, 0).DEPTH_SWIZZLING;
		}

		float getViewZ(const in float depth) {
			#if PERSPECTIVE_CAMERA == 1
				return perspectiveDepthToViewZ(depth, cameraNear, cameraFar);
			#else
				return orthographicDepthToViewZ(depth, cameraNear, cameraFar);
			#endif
		}

		vec3 computeNormalFromDepth(const vec2 uv) {
			vec2 size = vec2(textureSize(tDepth, 0));
			ivec2 p = ivec2(uv * size);
			float c0 = fetchDepth(p);
			float l2 = fetchDepth(p - ivec2(2, 0));
			float l1 = fetchDepth(p - ivec2(1, 0));
			float r1 = fetchDepth(p + ivec2(1, 0));
			float r2 = fetchDepth(p + ivec2(2, 0));
			float b2 = fetchDepth(p - ivec2(0, 2));
			float b1 = fetchDepth(p - ivec2(0, 1));
			float t1 = fetchDepth(p + ivec2(0, 1));
			float t2 = fetchDepth(p + ivec2(0, 2));
			float dl = abs((2.0 * l1 - l2) - c0);
			float dr = abs((2.0 * r1 - r2) - c0);
			float db = abs((2.0 * b1 - b2) - c0);
			float dt = abs((2.0 * t1 - t2) - c0);
			vec3 ce = getViewPosition(uv, c0).xyz;
			vec3 dpdx = (dl < dr) ? ce - getViewPosition((uv - vec2(1.0 / size.x, 0.0)), l1).xyz : -ce + getViewPosition((uv + vec2(1.0 / size.x, 0.0)), r1).xyz;
			vec3 dpdy = (db < dt) ? ce - getViewPosition((uv - vec2(0.0, 1.0 / size.y)), b1).xyz : -ce + getViewPosition((uv + vec2(0.0, 1.0 / size.y)), t1).xyz;
			return normalize(cross(dpdx, dpdy));
		}

		vec3 getViewNormal(const vec2 uv) {
			#if NORMAL_VECTOR_TYPE == 2
				return normalize(textureLod(tNormal, uv, 0.).rgb);
			#elif NORMAL_VECTOR_TYPE == 1
				return unpackRGBToNormal(textureLod(tNormal, uv, 0.).rgb);
			#else
				return computeNormalFromDepth(uv);
			#endif
		}

		vec3 getSceneUvAndDepth(vec3 sampleViewPos) {
			vec4 sampleClipPos = cameraProjectionMatrix * vec4(sampleViewPos, 1.);
			vec2 sampleUv = sampleClipPos.xy / sampleClipPos.w * 0.5 + 0.5;
			float sampleSceneDepth = getDepth(sampleUv);
			return vec3(sampleUv, sampleSceneDepth);
		}

		void main() {
			float depth = getDepth(vUv.xy);

			#ifdef USE_REVERSED_DEPTH_BUFFER
				if (depth <= 0.0) {
					discard;
					return;
				}
			#else
				if (depth >= 1.0) {
					discard;
					return;
				}
			#endif
			
			vec3 viewPos = getViewPosition(vUv, depth);
			vec3 viewNormal = getViewNormal(vUv);

			float radiusToUse = radius;
			float distanceFalloffToUse = thickness;
			#if SCREEN_SPACE_RADIUS == 1
				float radiusScale = getViewPosition(vec2(0.5 + float(SCREEN_SPACE_RADIUS_SCALE) / resolution.x, 0.0), depth).x;
				radiusToUse *= radiusScale;
				distanceFalloffToUse *= radiusScale;
			#endif

			#if SCENE_CLIP_BOX == 1
				vec3 worldPos = (cameraWorldMatrix * vec4(viewPos, 1.0)).xyz;
				float boxDistance = length(max(vec3(0.0), max(sceneBoxMin - worldPos, worldPos - sceneBoxMax)));
				if (boxDistance > radiusToUse) {
					discard;
					return;
				}
			#endif

			vec2 noiseResolution = vec2(textureSize(tNoise, 0));
			vec2 noiseUv = vUv * resolution / noiseResolution;
			vec4 noiseTexel = textureLod(tNoise, noiseUv, 0.0);
			vec3 randomVec = noiseTexel.xyz * 2.0 - 1.0;
			vec3 tangent = normalize(vec3(randomVec.xy, 0.));
			vec3 bitangent = vec3(-tangent.y, tangent.x, 0.);
			mat3 kernelMatrix = mat3(tangent, bitangent, vec3(0., 0., 1.));

			const int DIRECTIONS = SAMPLES < 30 ? 3 : 5;
			const int STEPS = (SAMPLES + DIRECTIONS - 1) / DIRECTIONS;
			float ao = 0.0;
			for (int i = 0; i < DIRECTIONS; ++i) {

				float angle = float(i) / float(DIRECTIONS) * PI;
				vec4 sampleDir = vec4(cos(angle), sin(angle), 0., 0.5 + 0.5 * noiseTexel.w);
				sampleDir.xyz = normalize(kernelMatrix * sampleDir.xyz);

				vec3 viewDir = normalize(-viewPos.xyz);
				vec3 sliceBitangent = normalize(cross(sampleDir.xyz, viewDir));
				vec3 sliceTangent = cross(sliceBitangent, viewDir);
				vec3 normalInSlice = normalize(viewNormal - sliceBitangent * dot(viewNormal, sliceBitangent));

				vec3 tangentToNormalInSlice = cross(normalInSlice, sliceBitangent);
				vec2 cosHorizons = vec2(dot(viewDir, tangentToNormalInSlice), dot(viewDir, -tangentToNormalInSlice));

				for (int j = 0; j < STEPS; ++j) {
					vec3 sampleViewOffset = sampleDir.xyz * radiusToUse * sampleDir.w * pow(float(j + 1) / float(STEPS), distanceExponent);

					vec3 sampleSceneUvDepth = getSceneUvAndDepth(viewPos + sampleViewOffset);
					vec3 sampleSceneViewPos = getViewPosition(sampleSceneUvDepth.xy, sampleSceneUvDepth.z);
					vec3 viewDelta = sampleSceneViewPos - viewPos;
					if (abs(viewDelta.z) < thickness) {
						float sampleCosHorizon = dot(viewDir, normalize(viewDelta));
						cosHorizons.x += max(0., (sampleCosHorizon - cosHorizons.x) * mix(1., 2. / float(j + 2), distanceFallOff));
					}

					sampleSceneUvDepth = getSceneUvAndDepth(viewPos - sampleViewOffset);
					sampleSceneViewPos = getViewPosition(sampleSceneUvDepth.xy, sampleSceneUvDepth.z);
					viewDelta = sampleSceneViewPos - viewPos;
					if (abs(viewDelta.z) < thickness) {
						float sampleCosHorizon = dot(viewDir, normalize(viewDelta));
						cosHorizons.y += max(0., (sampleCosHorizon - cosHorizons.y) * mix(1., 2. / float(j + 2), distanceFallOff));
					}
				}

				vec2 sinHorizons = sqrt(1. - cosHorizons * cosHorizons);
				float nx = dot(normalInSlice, sliceTangent);
				float ny = dot(normalInSlice, viewDir);
				float nxb = 1. / 2. * (acos(cosHorizons.y) - acos(cosHorizons.x) + sinHorizons.x * cosHorizons.x - sinHorizons.y * cosHorizons.y);
				float nyb = 1. / 2. * (2. - cosHorizons.x * cosHorizons.x - cosHorizons.y * cosHorizons.y);
				float occlusion = nx * nxb + ny * nyb;
				ao += occlusion;
			}

			ao = clamp(ao / float(DIRECTIONS), 0., 1.);
		#if SCENE_CLIP_BOX == 1
			ao = mix(ao, 1., smoothstep(0., radiusToUse, boxDistance));
		#endif
			ao = pow(ao, scale);

			gl_FragColor = FRAGMENT_OUTPUT;
		}`},tu={defines:{PERSPECTIVE_CAMERA:1},uniforms:{tDepth:{value:null},cameraNear:{value:null},cameraFar:{value:null}},vertexShader:`
		varying vec2 vUv;

		void main() {
			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
		}`,fragmentShader:`
		uniform sampler2D tDepth;
		uniform float cameraNear;
		uniform float cameraFar;
		varying vec2 vUv;

		#include <packing>

		float getLinearDepth( const in vec2 screenPosition ) {
			#if PERSPECTIVE_CAMERA == 1
				float fragCoordZ = texture2D( tDepth, screenPosition ).x;
				float viewZ = perspectiveDepthToViewZ( fragCoordZ, cameraNear, cameraFar );
				return viewZToOrthographicDepth( viewZ, cameraNear, cameraFar );
			#else
				return texture2D( tDepth, screenPosition ).x;
			#endif
		}

		void main() {
			float depth = getLinearDepth( vUv );
			gl_FragColor = vec4( vec3( 1.0 - depth ), 1.0 );

		}`},ch={uniforms:{tDiffuse:{value:null},intensity:{value:1}},vertexShader:`
		varying vec2 vUv;

		void main() {
			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
		}`,fragmentShader:`
		uniform float intensity;
		uniform sampler2D tDiffuse;
		varying vec2 vUv;

		void main() {
			vec4 texel = texture2D( tDiffuse, vUv );
			gl_FragColor = vec4(mix(vec3(1.), texel.rgb, intensity), texel.a);
		}`};function l3(o=5){const l=Math.floor(o)%2===0?Math.floor(o)+1:Math.floor(o),r=s3(l),c=r.length,s=new Uint8Array(c*4);for(let h=0;h<c;++h){const v=r[h],m=2*Math.PI*v/c,d=new ot(Math.cos(m),Math.sin(m),0).normalize();s[h*4]=(d.x*.5+.5)*255,s[h*4+1]=(d.y*.5+.5)*255,s[h*4+2]=127,s[h*4+3]=255}const f=new ha(s,l,l);return f.wrapS=Ea,f.wrapT=Ea,f.needsUpdate=!0,f}function s3(o){const l=Math.floor(o)%2===0?Math.floor(o)+1:Math.floor(o),r=l*l,c=Array(r).fill(0);let s=Math.floor(l/2),f=l-1;for(let h=1;h<=r;){if(s===-1&&f===l?(f=l-2,s=0):(f===l&&(f=0),s<0&&(s=l-1)),c[s*l+f]!==0){f-=2,s++;continue}else c[s*l+f]=h++;f++,s--}return c}const au={defines:{SAMPLES:16,SAMPLE_VECTORS:Np(16,2,1),NORMAL_VECTOR_TYPE:1,DEPTH_VALUE_SOURCE:0},uniforms:{tDiffuse:{value:null},tNormal:{value:null},tDepth:{value:null},tNoise:{value:null},resolution:{value:new Zt},cameraProjectionMatrixInverse:{value:new In},lumaPhi:{value:5},depthPhi:{value:5},normalPhi:{value:5},radius:{value:4},index:{value:0}},vertexShader:`

		varying vec2 vUv;

		void main() {
			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
		}`,fragmentShader:`

		varying vec2 vUv;

		uniform sampler2D tDiffuse;
		uniform sampler2D tNormal;
		uniform sampler2D tDepth;
		uniform sampler2D tNoise;
		uniform vec2 resolution;
		uniform mat4 cameraProjectionMatrixInverse;
		uniform float lumaPhi;
		uniform float depthPhi;
		uniform float normalPhi;
		uniform float radius;
		uniform int index;

		#include <common>
		#include <packing>

		#ifndef SAMPLE_LUMINANCE
		#define SAMPLE_LUMINANCE dot(vec3(0.2125, 0.7154, 0.0721), a)
		#endif

		#ifndef FRAGMENT_OUTPUT
		#define FRAGMENT_OUTPUT vec4(denoised, 1.)
		#endif

		float getLuminance(const in vec3 a) {
			return SAMPLE_LUMINANCE;
		}

		const vec3 poissonDisk[SAMPLES] = SAMPLE_VECTORS;

		vec3 getViewPosition( const in vec2 screenPosition, const in float depth ) {
			#ifdef USE_REVERSED_DEPTH_BUFFER
				vec4 clipSpacePosition = vec4( vec2( screenPosition ) * 2.0 - 1.0, depth, 1.0 );
			#else
				vec4 clipSpacePosition = vec4( vec3( screenPosition, depth ) * 2.0 - 1.0, 1.0 );
			#endif
			vec4 viewSpacePosition = cameraProjectionMatrixInverse * clipSpacePosition;
			return viewSpacePosition.xyz / viewSpacePosition.w;
		}

		float getDepth(const vec2 uv) {
		#if DEPTH_VALUE_SOURCE == 1
			return textureLod(tDepth, uv.xy, 0.0).a;
		#else
			return textureLod(tDepth, uv.xy, 0.0).r;
		#endif
		}

		float fetchDepth(const ivec2 uv) {
			#if DEPTH_VALUE_SOURCE == 1
				return texelFetch(tDepth, uv.xy, 0).a;
			#else
				return texelFetch(tDepth, uv.xy, 0).r;
			#endif
		}

		vec3 computeNormalFromDepth(const vec2 uv) {
			vec2 size = vec2(textureSize(tDepth, 0));
			ivec2 p = ivec2(uv * size);
			float c0 = fetchDepth(p);
			float l2 = fetchDepth(p - ivec2(2, 0));
			float l1 = fetchDepth(p - ivec2(1, 0));
			float r1 = fetchDepth(p + ivec2(1, 0));
			float r2 = fetchDepth(p + ivec2(2, 0));
			float b2 = fetchDepth(p - ivec2(0, 2));
			float b1 = fetchDepth(p - ivec2(0, 1));
			float t1 = fetchDepth(p + ivec2(0, 1));
			float t2 = fetchDepth(p + ivec2(0, 2));
			float dl = abs((2.0 * l1 - l2) - c0);
			float dr = abs((2.0 * r1 - r2) - c0);
			float db = abs((2.0 * b1 - b2) - c0);
			float dt = abs((2.0 * t1 - t2) - c0);
			vec3 ce = getViewPosition(uv, c0).xyz;
			vec3 dpdx = (dl < dr) ?  ce - getViewPosition((uv - vec2(1.0 / size.x, 0.0)), l1).xyz
									: -ce + getViewPosition((uv + vec2(1.0 / size.x, 0.0)), r1).xyz;
			vec3 dpdy = (db < dt) ?  ce - getViewPosition((uv - vec2(0.0, 1.0 / size.y)), b1).xyz
									: -ce + getViewPosition((uv + vec2(0.0, 1.0 / size.y)), t1).xyz;
			return normalize(cross(dpdx, dpdy));
		}

		vec3 getViewNormal(const vec2 uv) {
		#if NORMAL_VECTOR_TYPE == 2
			return normalize(textureLod(tNormal, uv, 0.).rgb);
		#elif NORMAL_VECTOR_TYPE == 1
			return unpackRGBToNormal(textureLod(tNormal, uv, 0.).rgb);
		#else
			return computeNormalFromDepth(uv);
		#endif
		}

		void denoiseSample(in vec3 center, in vec3 viewNormal, in vec3 viewPos, in vec2 sampleUv, inout vec3 denoised, inout float totalWeight) {
			vec4 sampleTexel = textureLod(tDiffuse, sampleUv, 0.0);
			float sampleDepth = getDepth(sampleUv);
			vec3 sampleNormal = getViewNormal(sampleUv);
			vec3 neighborColor = sampleTexel.rgb;
			vec3 viewPosSample = getViewPosition(sampleUv, sampleDepth);

			float normalDiff = dot(viewNormal, sampleNormal);
			float normalSimilarity = pow(max(normalDiff, 0.), normalPhi);
			float lumaDiff = abs(getLuminance(neighborColor) - getLuminance(center));
			float lumaSimilarity = max(1.0 - lumaDiff / lumaPhi, 0.0);
			float depthDiff = abs(dot(viewPos - viewPosSample, viewNormal));
			float depthSimilarity = max(1. - depthDiff / depthPhi, 0.);
			float w = lumaSimilarity * depthSimilarity * normalSimilarity;

			denoised += w * neighborColor;
			totalWeight += w;
		}

		void main() {
			float depth = getDepth(vUv.xy);
			vec3 viewNormal = getViewNormal(vUv);
			if (depth == 1. || dot(viewNormal, viewNormal) == 0.) {
				discard;
				return;
			}
			vec4 texel = textureLod(tDiffuse, vUv, 0.0);
			vec3 center = texel.rgb;
			vec3 viewPos = getViewPosition(vUv, depth);

			vec2 noiseResolution = vec2(textureSize(tNoise, 0));
			vec2 noiseUv = vUv * resolution / noiseResolution;
			vec4 noiseTexel = textureLod(tNoise, noiseUv, 0.0);
      		vec2 noiseVec = vec2(sin(noiseTexel[index % 4] * 2. * PI), cos(noiseTexel[index % 4] * 2. * PI));
    		mat2 rotationMatrix = mat2(noiseVec.x, -noiseVec.y, noiseVec.x, noiseVec.y);

			float totalWeight = 1.0;
			vec3 denoised = texel.rgb;
			for (int i = 0; i < SAMPLES; i++) {
				vec3 sampleDir = poissonDisk[i];
				vec2 offset = rotationMatrix * (sampleDir.xy * (1. + sampleDir.z * (radius - 1.)) / resolution);
				vec2 sampleUv = vUv + offset;
				denoiseSample(center, viewNormal, viewPos, sampleUv, denoised, totalWeight);
			}

			if (totalWeight > 0.) {
				denoised /= totalWeight;
			}
			gl_FragColor = FRAGMENT_OUTPUT;
		}`};function Np(o,l,r){const c=i3(o,l,r);let s="vec3[SAMPLES](";for(let f=0;f<o;f++){const h=c[f];s+=`vec3(${h.x}, ${h.y}, ${h.z})${f<o-1?",":")"}`}return s}function i3(o,l,r){const c=[];for(let s=0;s<o;s++){const f=2*Math.PI*l*s/o,h=Math.pow(s/(o-1),r);c.push(new ot(Math.cos(f),Math.sin(f),h))}return c}class r3{constructor(l=Math){this.grad3=[[1,1,0],[-1,1,0],[1,-1,0],[-1,-1,0],[1,0,1],[-1,0,1],[1,0,-1],[-1,0,-1],[0,1,1],[0,-1,1],[0,1,-1],[0,-1,-1]],this.grad4=[[0,1,1,1],[0,1,1,-1],[0,1,-1,1],[0,1,-1,-1],[0,-1,1,1],[0,-1,1,-1],[0,-1,-1,1],[0,-1,-1,-1],[1,0,1,1],[1,0,1,-1],[1,0,-1,1],[1,0,-1,-1],[-1,0,1,1],[-1,0,1,-1],[-1,0,-1,1],[-1,0,-1,-1],[1,1,0,1],[1,1,0,-1],[1,-1,0,1],[1,-1,0,-1],[-1,1,0,1],[-1,1,0,-1],[-1,-1,0,1],[-1,-1,0,-1],[1,1,1,0],[1,1,-1,0],[1,-1,1,0],[1,-1,-1,0],[-1,1,1,0],[-1,1,-1,0],[-1,-1,1,0],[-1,-1,-1,0]],this.p=[];for(let r=0;r<256;r++)this.p[r]=Math.floor(l.random()*256);this.perm=[];for(let r=0;r<512;r++)this.perm[r]=this.p[r&255];this.simplex=[[0,1,2,3],[0,1,3,2],[0,0,0,0],[0,2,3,1],[0,0,0,0],[0,0,0,0],[0,0,0,0],[1,2,3,0],[0,2,1,3],[0,0,0,0],[0,3,1,2],[0,3,2,1],[0,0,0,0],[0,0,0,0],[0,0,0,0],[1,3,2,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[1,2,0,3],[0,0,0,0],[1,3,0,2],[0,0,0,0],[0,0,0,0],[0,0,0,0],[2,3,0,1],[2,3,1,0],[1,0,2,3],[1,0,3,2],[0,0,0,0],[0,0,0,0],[0,0,0,0],[2,0,3,1],[0,0,0,0],[2,1,3,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[0,0,0,0],[2,0,1,3],[0,0,0,0],[0,0,0,0],[0,0,0,0],[3,0,1,2],[3,0,2,1],[0,0,0,0],[3,1,2,0],[2,1,0,3],[0,0,0,0],[0,0,0,0],[0,0,0,0],[3,1,0,2],[0,0,0,0],[3,2,0,1],[3,2,1,0]]}noise(l,r){let c,s,f;const h=.5*(Math.sqrt(3)-1),v=(l+r)*h,m=Math.floor(l+v),d=Math.floor(r+v),x=(3-Math.sqrt(3))/6,b=(m+d)*x,T=m-b,A=d-b,R=l-T,L=r-A;let S,j;R>L?(S=1,j=0):(S=0,j=1);const P=R-S+x,k=L-j+x,_=R-1+2*x,$=L-1+2*x,Z=m&255,le=d&255,W=this.perm[Z+this.perm[le]]%12,J=this.perm[Z+S+this.perm[le+j]]%12,ye=this.perm[Z+1+this.perm[le+1]]%12;let Me=.5-R*R-L*L;Me<0?c=0:(Me*=Me,c=Me*Me*this._dot(this.grad3[W],R,L));let G=.5-P*P-k*k;G<0?s=0:(G*=G,s=G*G*this._dot(this.grad3[J],P,k));let N=.5-_*_-$*$;return N<0?f=0:(N*=N,f=N*N*this._dot(this.grad3[ye],_,$)),70*(c+s+f)}noise3d(l,r,c){let s,f,h,v;const d=(l+r+c)*.3333333333333333,x=Math.floor(l+d),b=Math.floor(r+d),T=Math.floor(c+d),A=1/6,R=(x+b+T)*A,L=x-R,S=b-R,j=T-R,P=l-L,k=r-S,_=c-j;let $,Z,le,W,J,ye;P>=k?k>=_?($=1,Z=0,le=0,W=1,J=1,ye=0):P>=_?($=1,Z=0,le=0,W=1,J=0,ye=1):($=0,Z=0,le=1,W=1,J=0,ye=1):k<_?($=0,Z=0,le=1,W=0,J=1,ye=1):P<_?($=0,Z=1,le=0,W=0,J=1,ye=1):($=0,Z=1,le=0,W=1,J=1,ye=0);const Me=P-$+A,G=k-Z+A,N=_-le+A,se=P-W+2*A,ne=k-J+2*A,U=_-ye+2*A,K=P-1+3*A,B=k-1+3*A,ee=_-1+3*A,be=x&255,C=b&255,Q=T&255,me=this.perm[be+this.perm[C+this.perm[Q]]]%12,F=this.perm[be+$+this.perm[C+Z+this.perm[Q+le]]]%12,pe=this.perm[be+W+this.perm[C+J+this.perm[Q+ye]]]%12,ve=this.perm[be+1+this.perm[C+1+this.perm[Q+1]]]%12;let Ee=.6-P*P-k*k-_*_;Ee<0?s=0:(Ee*=Ee,s=Ee*Ee*this._dot3(this.grad3[me],P,k,_));let ke=.6-Me*Me-G*G-N*N;ke<0?f=0:(ke*=ke,f=ke*ke*this._dot3(this.grad3[F],Me,G,N));let ue=.6-se*se-ne*ne-U*U;ue<0?h=0:(ue*=ue,h=ue*ue*this._dot3(this.grad3[pe],se,ne,U));let Ke=.6-K*K-B*B-ee*ee;return Ke<0?v=0:(Ke*=Ke,v=Ke*Ke*this._dot3(this.grad3[ve],K,B,ee)),32*(s+f+h+v)}noise4d(l,r,c,s){const f=this.grad4,h=this.simplex,v=this.perm,m=(Math.sqrt(5)-1)/4,d=(5-Math.sqrt(5))/20;let x,b,T,A,R;const L=(l+r+c+s)*m,S=Math.floor(l+L),j=Math.floor(r+L),P=Math.floor(c+L),k=Math.floor(s+L),_=(S+j+P+k)*d,$=S-_,Z=j-_,le=P-_,W=k-_,J=l-$,ye=r-Z,Me=c-le,G=s-W,N=J>ye?32:0,se=J>Me?16:0,ne=ye>Me?8:0,U=J>G?4:0,K=ye>G?2:0,B=Me>G?1:0,ee=N+se+ne+U+K+B,be=h[ee][0]>=3?1:0,C=h[ee][1]>=3?1:0,Q=h[ee][2]>=3?1:0,me=h[ee][3]>=3?1:0,F=h[ee][0]>=2?1:0,pe=h[ee][1]>=2?1:0,ve=h[ee][2]>=2?1:0,Ee=h[ee][3]>=2?1:0,ke=h[ee][0]>=1?1:0,ue=h[ee][1]>=1?1:0,Ke=h[ee][2]>=1?1:0,I=h[ee][3]>=1?1:0,De=J-be+d,E=ye-C+d,Pe=Me-Q+d,Je=G-me+d,tt=J-F+2*d,Ct=ye-pe+2*d,Ft=Me-ve+2*d,It=G-Ee+2*d,ia=J-ke+3*d,na=ye-ue+3*d,hn=Me-Ke+3*d,Na=G-I+3*d,Et=J-1+4*d,wo=ye-1+4*d,ra=Me-1+4*d,Da=G-1+4*d,Wa=S&255,dn=j&255,ka=P&255,mn=k&255,Ja=v[Wa+v[dn+v[ka+v[mn]]]]%32,pn=v[Wa+be+v[dn+C+v[ka+Q+v[mn+me]]]]%32,oa=v[Wa+F+v[dn+pe+v[ka+ve+v[mn+Ee]]]]%32,vn=v[Wa+ke+v[dn+ue+v[ka+Ke+v[mn+I]]]]%32,da=v[Wa+1+v[dn+1+v[ka+1+v[mn+1]]]]%32;let bo=.6-J*J-ye*ye-Me*Me-G*G;bo<0?x=0:(bo*=bo,x=bo*bo*this._dot4(f[Ja],J,ye,Me,G));let Mo=.6-De*De-E*E-Pe*Pe-Je*Je;Mo<0?b=0:(Mo*=Mo,b=Mo*Mo*this._dot4(f[pn],De,E,Pe,Je));let ft=.6-tt*tt-Ct*Ct-Ft*Ft-It*It;ft<0?T=0:(ft*=ft,T=ft*ft*this._dot4(f[oa],tt,Ct,Ft,It));let Ua=.6-ia*ia-na*na-hn*hn-Na*Na;Ua<0?A=0:(Ua*=Ua,A=Ua*Ua*this._dot4(f[vn],ia,na,hn,Na));let Xa=.6-Et*Et-wo*wo-ra*ra-Da*Da;return Xa<0?R=0:(Xa*=Xa,R=Xa*Xa*this._dot4(f[da],Et,wo,ra,Da)),27*(x+b+T+A+R)}_dot(l,r,c){return l[0]*r+l[1]*c}_dot3(l,r,c,s){return l[0]*r+l[1]*c+l[2]*s}_dot4(l,r,c,s,f){return l[0]*r+l[1]*c+l[2]*s+l[3]*f}}class xo extends Hi{constructor(l,r,c=512,s=512,f,h,v){super(),this.width=c,this.height=s,this.clear=!0,this.camera=r,this.scene=l,this.output=0,this._renderGBuffer=!0,this._visibilityCache=[],this.blendIntensity=1,this.pdRings=2,this.pdRadiusExponent=2,this.pdSamples=16,this.gtaoNoiseTexture=l3(),this.pdNoiseTexture=this._generateNoise(),this.gtaoRenderTarget=new Fs(this.width,this.height,{type:il}),this.pdRenderTarget=this.gtaoRenderTarget.clone(),this.gtaoMaterial=new Ra({defines:Object.assign({},eu.defines),uniforms:ol.clone(eu.uniforms),vertexShader:eu.vertexShader,fragmentShader:eu.fragmentShader,blending:Xl,depthTest:!1,depthWrite:!1}),this.gtaoMaterial.defines.PERSPECTIVE_CAMERA=this.camera.isPerspectiveCamera?1:0,this.gtaoMaterial.uniforms.tNoise.value=this.gtaoNoiseTexture,this.gtaoMaterial.uniforms.resolution.value.set(this.width,this.height),this.gtaoMaterial.uniforms.cameraNear.value=this.camera.near,this.gtaoMaterial.uniforms.cameraFar.value=this.camera.far,this.normalMaterial=new og,this.normalMaterial.blending=Xl,this.pdMaterial=new Ra({defines:Object.assign({},au.defines),uniforms:ol.clone(au.uniforms),vertexShader:au.vertexShader,fragmentShader:au.fragmentShader,depthTest:!1,depthWrite:!1}),this.pdMaterial.uniforms.tDiffuse.value=this.gtaoRenderTarget.texture,this.pdMaterial.uniforms.tNoise.value=this.pdNoiseTexture,this.pdMaterial.uniforms.resolution.value.set(this.width,this.height),this.pdMaterial.uniforms.lumaPhi.value=10,this.pdMaterial.uniforms.depthPhi.value=2,this.pdMaterial.uniforms.normalPhi.value=3,this.pdMaterial.uniforms.radius.value=8,this.depthRenderMaterial=new Ra({defines:Object.assign({},tu.defines),uniforms:ol.clone(tu.uniforms),vertexShader:tu.vertexShader,fragmentShader:tu.fragmentShader,blending:Xl}),this.depthRenderMaterial.uniforms.cameraNear.value=this.camera.near,this.depthRenderMaterial.uniforms.cameraFar.value=this.camera.far,this.copyMaterial=new Ra({uniforms:ol.clone(Oi.uniforms),vertexShader:Oi.vertexShader,fragmentShader:Oi.fragmentShader,transparent:!0,depthTest:!1,depthWrite:!1,blendSrc:g1,blendDst:I0,blendEquation:Q0,blendSrcAlpha:v1,blendDstAlpha:I0,blendEquationAlpha:Q0}),this.blendMaterial=new Ra({uniforms:ol.clone(ch.uniforms),vertexShader:ch.vertexShader,fragmentShader:ch.fragmentShader,transparent:!0,depthTest:!1,depthWrite:!1,blending:lg,blendSrc:g1,blendDst:I0,blendEquation:Q0,blendSrcAlpha:v1,blendDstAlpha:I0,blendEquationAlpha:Q0}),this._fsQuad=new Su(null),this._originalClearColor=new Lt,this.setGBuffer(f?f.depthTexture:void 0,f?f.normalTexture:void 0),h!==void 0&&this.updateGtaoMaterial(h),v!==void 0&&this.updatePdMaterial(v)}setSize(l,r){this.width=l,this.height=r,this.gtaoRenderTarget.setSize(l,r),this.normalRenderTarget.setSize(l,r),this.pdRenderTarget.setSize(l,r),this.gtaoMaterial.uniforms.resolution.value.set(l,r),this.gtaoMaterial.uniforms.cameraProjectionMatrix.value.copy(this.camera.projectionMatrix),this.gtaoMaterial.uniforms.cameraProjectionMatrixInverse.value.copy(this.camera.projectionMatrixInverse),this.pdMaterial.uniforms.resolution.value.set(l,r),this.pdMaterial.uniforms.cameraProjectionMatrixInverse.value.copy(this.camera.projectionMatrixInverse)}dispose(){this.gtaoNoiseTexture.dispose(),this.pdNoiseTexture.dispose(),this.normalRenderTarget.dispose(),this.gtaoRenderTarget.dispose(),this.pdRenderTarget.dispose(),this.normalMaterial.dispose(),this.pdMaterial.dispose(),this.copyMaterial.dispose(),this.depthRenderMaterial.dispose(),this._fsQuad.dispose()}get gtaoMap(){return this.pdRenderTarget.texture}setGBuffer(l,r){l!==void 0?(this.depthTexture=l,this.normalTexture=r,this._renderGBuffer=!1):(this.depthTexture=new sg,this.depthTexture.format=ig,this.depthTexture.type=rg,this.normalRenderTarget=new Fs(this.width,this.height,{minFilter:qs,magFilter:qs,type:il,depthTexture:this.depthTexture}),this.normalTexture=this.normalRenderTarget.texture,this._renderGBuffer=!0);const c=this.normalTexture?1:0,s=this.depthTexture===this.normalTexture?"w":"x";this.gtaoMaterial.defines.NORMAL_VECTOR_TYPE=c,this.gtaoMaterial.defines.DEPTH_SWIZZLING=s,this.gtaoMaterial.uniforms.tNormal.value=this.normalTexture,this.gtaoMaterial.uniforms.tDepth.value=this.depthTexture,this.pdMaterial.defines.NORMAL_VECTOR_TYPE=c,this.pdMaterial.defines.DEPTH_SWIZZLING=s,this.pdMaterial.uniforms.tNormal.value=this.normalTexture,this.pdMaterial.uniforms.tDepth.value=this.depthTexture,this.depthRenderMaterial.uniforms.tDepth.value=this.normalRenderTarget.depthTexture}setSceneClipBox(l){l?(this.gtaoMaterial.needsUpdate=this.gtaoMaterial.defines.SCENE_CLIP_BOX!==1,this.gtaoMaterial.defines.SCENE_CLIP_BOX=1,this.gtaoMaterial.uniforms.sceneBoxMin.value.copy(l.min),this.gtaoMaterial.uniforms.sceneBoxMax.value.copy(l.max)):(this.gtaoMaterial.needsUpdate=this.gtaoMaterial.defines.SCENE_CLIP_BOX===0,this.gtaoMaterial.defines.SCENE_CLIP_BOX=0)}updateGtaoMaterial(l){l.radius!==void 0&&(this.gtaoMaterial.uniforms.radius.value=l.radius),l.distanceExponent!==void 0&&(this.gtaoMaterial.uniforms.distanceExponent.value=l.distanceExponent),l.thickness!==void 0&&(this.gtaoMaterial.uniforms.thickness.value=l.thickness),l.distanceFallOff!==void 0&&(this.gtaoMaterial.uniforms.distanceFallOff.value=l.distanceFallOff,this.gtaoMaterial.needsUpdate=!0),l.scale!==void 0&&(this.gtaoMaterial.uniforms.scale.value=l.scale),l.samples!==void 0&&l.samples!==this.gtaoMaterial.defines.SAMPLES&&(this.gtaoMaterial.defines.SAMPLES=l.samples,this.gtaoMaterial.needsUpdate=!0),l.screenSpaceRadius!==void 0&&(l.screenSpaceRadius?1:0)!==this.gtaoMaterial.defines.SCREEN_SPACE_RADIUS&&(this.gtaoMaterial.defines.SCREEN_SPACE_RADIUS=l.screenSpaceRadius?1:0,this.gtaoMaterial.needsUpdate=!0)}updatePdMaterial(l){let r=!1;l.lumaPhi!==void 0&&(this.pdMaterial.uniforms.lumaPhi.value=l.lumaPhi),l.depthPhi!==void 0&&(this.pdMaterial.uniforms.depthPhi.value=l.depthPhi),l.normalPhi!==void 0&&(this.pdMaterial.uniforms.normalPhi.value=l.normalPhi),l.radius!==void 0&&l.radius!==this.radius&&(this.pdMaterial.uniforms.radius.value=l.radius),l.radiusExponent!==void 0&&l.radiusExponent!==this.pdRadiusExponent&&(this.pdRadiusExponent=l.radiusExponent,r=!0),l.rings!==void 0&&l.rings!==this.pdRings&&(this.pdRings=l.rings,r=!0),l.samples!==void 0&&l.samples!==this.pdSamples&&(this.pdSamples=l.samples,r=!0),r&&(this.pdMaterial.defines.SAMPLES=this.pdSamples,this.pdMaterial.defines.SAMPLE_VECTORS=Np(this.pdSamples,this.pdRings,this.pdRadiusExponent),this.pdMaterial.needsUpdate=!0)}render(l,r,c){switch(this._renderGBuffer&&(this._overrideVisibility(),this._renderOverride(l,this.normalMaterial,this.normalRenderTarget,7829503,1),this._restoreVisibility()),this.gtaoMaterial.uniforms.cameraNear.value=this.camera.near,this.gtaoMaterial.uniforms.cameraFar.value=this.camera.far,this.gtaoMaterial.uniforms.cameraProjectionMatrix.value.copy(this.camera.projectionMatrix),this.gtaoMaterial.uniforms.cameraProjectionMatrixInverse.value.copy(this.camera.projectionMatrixInverse),this.gtaoMaterial.uniforms.cameraWorldMatrix.value.copy(this.camera.matrixWorld),this._renderPass(l,this.gtaoMaterial,this.gtaoRenderTarget,16777215,1),this.pdMaterial.uniforms.cameraProjectionMatrixInverse.value.copy(this.camera.projectionMatrixInverse),this._renderPass(l,this.pdMaterial,this.pdRenderTarget,16777215,1),this.output){case xo.OUTPUT.Off:break;case xo.OUTPUT.Diffuse:this.copyMaterial.uniforms.tDiffuse.value=c.texture,this.copyMaterial.blending=Xl,this._renderPass(l,this.copyMaterial,this.renderToScreen?null:r);break;case xo.OUTPUT.AO:this.copyMaterial.uniforms.tDiffuse.value=this.gtaoRenderTarget.texture,this.copyMaterial.blending=Xl,this._renderPass(l,this.copyMaterial,this.renderToScreen?null:r);break;case xo.OUTPUT.Denoise:this.copyMaterial.uniforms.tDiffuse.value=this.pdRenderTarget.texture,this.copyMaterial.blending=Xl,this._renderPass(l,this.copyMaterial,this.renderToScreen?null:r);break;case xo.OUTPUT.Depth:this.depthRenderMaterial.uniforms.cameraNear.value=this.camera.near,this.depthRenderMaterial.uniforms.cameraFar.value=this.camera.far,this._renderPass(l,this.depthRenderMaterial,this.renderToScreen?null:r);break;case xo.OUTPUT.Normal:this.copyMaterial.uniforms.tDiffuse.value=this.normalRenderTarget.texture,this.copyMaterial.blending=Xl,this._renderPass(l,this.copyMaterial,this.renderToScreen?null:r);break;case xo.OUTPUT.Default:this.copyMaterial.uniforms.tDiffuse.value=c.texture,this.copyMaterial.blending=Xl,this._renderPass(l,this.copyMaterial,this.renderToScreen?null:r),this.blendMaterial.uniforms.intensity.value=this.blendIntensity,this.blendMaterial.uniforms.tDiffuse.value=this.pdRenderTarget.texture,this._renderPass(l,this.blendMaterial,this.renderToScreen?null:r);break;default:console.warn("THREE.GTAOPass: Unknown output type.")}}_renderPass(l,r,c,s,f){l.getClearColor(this._originalClearColor);const h=l.getClearAlpha(),v=l.autoClear;l.setRenderTarget(c),l.autoClear=!1,s!=null&&(l.setClearColor(s),l.setClearAlpha(f||0),l.clear()),this._fsQuad.material=r,this._fsQuad.render(l),l.autoClear=v,l.setClearColor(this._originalClearColor),l.setClearAlpha(h)}_renderOverride(l,r,c,s,f){l.getClearColor(this._originalClearColor);const h=l.getClearAlpha(),v=l.autoClear;l.setRenderTarget(c),l.autoClear=!1,s=r.clearColor||s,f=r.clearAlpha||f,s!=null&&(l.setClearColor(s),l.setClearAlpha(f||0),l.clear()),this.scene.overrideMaterial=r,l.render(this.scene,this.camera),this.scene.overrideMaterial=null,l.autoClear=v,l.setClearColor(this._originalClearColor),l.setClearAlpha(h)}_overrideVisibility(){const l=this.scene,r=this._visibilityCache;l.traverse(function(c){(c.isPoints||c.isLine||c.isLine2)&&c.visible&&(c.visible=!1,r.push(c))})}_restoreVisibility(){const l=this._visibilityCache;for(let r=0;r<l.length;r++)l[r].visible=!0;l.length=0}_generateNoise(l=64){const r=new r3,c=l*l*4,s=new Uint8Array(c);for(let h=0;h<l;h++)for(let v=0;v<l;v++){const m=h,d=v;s[(h*l+v)*4]=(r.noise(m,d)*.5+.5)*255,s[(h*l+v)*4+1]=(r.noise(m+l,d)*.5+.5)*255,s[(h*l+v)*4+2]=(r.noise(m,d+l)*.5+.5)*255,s[(h*l+v)*4+3]=(r.noise(m+l,d+l)*.5+.5)*255}const f=new ha(s,l,l,Qn,wh);return f.wrapS=Ea,f.wrapT=Ea,f.needsUpdate=!0,f}}xo.OUTPUT={Off:-1,Default:0,Diffuse:1,Depth:2,Normal:3,AO:4,Denoise:5};const nu={name:"OutputShader",uniforms:{tDiffuse:{value:null},toneMappingExposure:{value:1}},vertexShader:`
		precision highp float;

		uniform mat4 modelViewMatrix;
		uniform mat4 projectionMatrix;

		attribute vec3 position;
		attribute vec2 uv;

		varying vec2 vUv;

		void main() {

			vUv = uv;
			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		precision highp float;

		uniform sampler2D tDiffuse;

		#include <tonemapping_pars_fragment>
		#include <colorspace_pars_fragment>

		varying vec2 vUv;

		void main() {

			gl_FragColor = texture2D( tDiffuse, vUv );

			// tone mapping

			#ifdef LINEAR_TONE_MAPPING

				gl_FragColor.rgb = LinearToneMapping( gl_FragColor.rgb );

			#elif defined( REINHARD_TONE_MAPPING )

				gl_FragColor.rgb = ReinhardToneMapping( gl_FragColor.rgb );

			#elif defined( CINEON_TONE_MAPPING )

				gl_FragColor.rgb = CineonToneMapping( gl_FragColor.rgb );

			#elif defined( ACES_FILMIC_TONE_MAPPING )

				gl_FragColor.rgb = ACESFilmicToneMapping( gl_FragColor.rgb );

			#elif defined( AGX_TONE_MAPPING )

				gl_FragColor.rgb = AgXToneMapping( gl_FragColor.rgb );

			#elif defined( NEUTRAL_TONE_MAPPING )

				gl_FragColor.rgb = NeutralToneMapping( gl_FragColor.rgb );

			#elif defined( CUSTOM_TONE_MAPPING )

				gl_FragColor.rgb = CustomToneMapping( gl_FragColor.rgb );

			#endif

			// color space

			#ifdef SRGB_TRANSFER

				gl_FragColor = sRGBTransferOETF( gl_FragColor );

			#endif

		}`};class c3 extends Hi{constructor(){super(),this.isOutputPass=!0,this.uniforms=ol.clone(nu.uniforms),this.material=new cg({name:nu.name,uniforms:this.uniforms,vertexShader:nu.vertexShader,fragmentShader:nu.fragmentShader}),this._fsQuad=new Su(this.material),this._outputColorSpace=null,this._toneMapping=null}render(l,r,c){this.uniforms.tDiffuse.value=c.texture,this.uniforms.toneMappingExposure.value=l.toneMappingExposure,(this._outputColorSpace!==l.outputColorSpace||this._toneMapping!==l.toneMapping)&&(this._outputColorSpace=l.outputColorSpace,this._toneMapping=l.toneMapping,this.material.defines={},ug.getTransfer(this._outputColorSpace)===fg&&(this.material.defines.SRGB_TRANSFER=""),this._toneMapping===hg?this.material.defines.LINEAR_TONE_MAPPING="":this._toneMapping===dg?this.material.defines.REINHARD_TONE_MAPPING="":this._toneMapping===mg?this.material.defines.CINEON_TONE_MAPPING="":this._toneMapping===up?this.material.defines.ACES_FILMIC_TONE_MAPPING="":this._toneMapping===pg?this.material.defines.AGX_TONE_MAPPING="":this._toneMapping===vg?this.material.defines.NEUTRAL_TONE_MAPPING="":this._toneMapping===gg&&(this.material.defines.CUSTOM_TONE_MAPPING=""),this.material.needsUpdate=!0),this.renderToScreen===!0?(l.setRenderTarget(null),this._fsQuad.render(l)):(l.setRenderTarget(r),this.clear&&l.clear(l.autoClearColor,l.autoClearDepth,l.autoClearStencil),this._fsQuad.render(l))}dispose(){this.material.dispose(),this._fsQuad.dispose()}}class u3 extends Hi{constructor(l,r,c=null,s=null,f=null){super(),this.scene=l,this.camera=r,this.overrideMaterial=c,this.clearColor=s,this.clearAlpha=f,this.clear=!0,this.clearDepth=!1,this.needsSwap=!1,this.isRenderPass=!0,this._oldClearColor=new Lt}render(l,r,c){const s=l.autoClear;l.autoClear=!1;let f,h;this.overrideMaterial!==null&&(h=this.scene.overrideMaterial,this.scene.overrideMaterial=this.overrideMaterial),this.clearColor!==null&&(l.getClearColor(this._oldClearColor),l.setClearColor(this.clearColor,l.getClearAlpha())),this.clearAlpha!==null&&(f=l.getClearAlpha(),l.setClearAlpha(this.clearAlpha)),this.clearDepth==!0&&l.clearDepth(),l.setRenderTarget(this.renderToScreen?null:c),this.clear===!0&&l.clear(l.autoClearColor,l.autoClearDepth,l.autoClearStencil),l.render(this.scene,this.camera),this.clearColor!==null&&l.setClearColor(this._oldClearColor),this.clearAlpha!==null&&l.setClearAlpha(f),this.overrideMaterial!==null&&(this.scene.overrideMaterial=h),l.autoClear=s}}const f3={uniforms:{tDiffuse:{value:null},luminosityThreshold:{value:1},smoothWidth:{value:1},defaultColor:{value:new Lt(0)},defaultOpacity:{value:0}},vertexShader:`

		varying vec2 vUv;

		void main() {

			vUv = uv;

			gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

		}`,fragmentShader:`

		uniform sampler2D tDiffuse;
		uniform vec3 defaultColor;
		uniform float defaultOpacity;
		uniform float luminosityThreshold;
		uniform float smoothWidth;

		varying vec2 vUv;

		void main() {

			vec4 texel = texture2D( tDiffuse, vUv );

			float v = luminance( texel.xyz );

			vec4 outputColor = vec4( defaultColor.rgb, defaultOpacity );

			float alpha = smoothstep( luminosityThreshold, luminosityThreshold + smoothWidth, v );

			gl_FragColor = mix( outputColor, texel, alpha );

		}`};class Lr extends Hi{constructor(l,r=1,c,s){super(),this.strength=r,this.radius=c,this.threshold=s,this.resolution=l!==void 0?new Zt(l.x,l.y):new Zt(256,256),this.clearColor=new Lt(0,0,0),this.needsSwap=!1,this.renderTargetsHorizontal=[],this.renderTargetsVertical=[],this.nMips=5;let f=Math.round(this.resolution.x/2),h=Math.round(this.resolution.y/2);this.renderTargetBright=new Fs(f,h,{type:il}),this.renderTargetBright.texture.name="UnrealBloomPass.bright",this.renderTargetBright.texture.generateMipmaps=!1;for(let x=0;x<this.nMips;x++){const b=new Fs(f,h,{type:il});b.texture.name="UnrealBloomPass.h"+x,b.texture.generateMipmaps=!1,this.renderTargetsHorizontal.push(b);const T=new Fs(f,h,{type:il});T.texture.name="UnrealBloomPass.v"+x,T.texture.generateMipmaps=!1,this.renderTargetsVertical.push(T),f=Math.round(f/2),h=Math.round(h/2)}const v=f3;this.highPassUniforms=ol.clone(v.uniforms),this.highPassUniforms.luminosityThreshold.value=s,this.highPassUniforms.smoothWidth.value=.01,this.materialHighPassFilter=new Ra({uniforms:this.highPassUniforms,vertexShader:v.vertexShader,fragmentShader:v.fragmentShader}),this.separableBlurMaterials=[];const m=[6,10,14,18,22];f=Math.round(this.resolution.x/2),h=Math.round(this.resolution.y/2);for(let x=0;x<this.nMips;x++)this.separableBlurMaterials.push(this._getSeparableBlurMaterial(m[x])),this.separableBlurMaterials[x].uniforms.invSize.value=new Zt(1/f,1/h),f=Math.round(f/2),h=Math.round(h/2);this.compositeMaterial=this._getCompositeMaterial(this.nMips),this.compositeMaterial.uniforms.blurTexture1.value=this.renderTargetsVertical[0].texture,this.compositeMaterial.uniforms.blurTexture2.value=this.renderTargetsVertical[1].texture,this.compositeMaterial.uniforms.blurTexture3.value=this.renderTargetsVertical[2].texture,this.compositeMaterial.uniforms.blurTexture4.value=this.renderTargetsVertical[3].texture,this.compositeMaterial.uniforms.blurTexture5.value=this.renderTargetsVertical[4].texture,this.compositeMaterial.uniforms.bloomStrength.value=r,this.compositeMaterial.uniforms.bloomRadius.value=.1;const d=[1,.8,.6,.4,.2];this.compositeMaterial.uniforms.bloomFactors.value=d,this.bloomTintColors=[new ot(1,1,1),new ot(1,1,1),new ot(1,1,1),new ot(1,1,1),new ot(1,1,1)],this.compositeMaterial.uniforms.bloomTintColors.value=this.bloomTintColors,this.copyUniforms=ol.clone(Oi.uniforms),this.blendMaterial=new Ra({uniforms:this.copyUniforms,vertexShader:Oi.vertexShader,fragmentShader:Oi.fragmentShader,premultipliedAlpha:!0,blending:yg,depthTest:!1,depthWrite:!1,transparent:!0}),this._oldClearColor=new Lt,this._oldClearAlpha=1,this._basic=new zn,this._fsQuad=new Su(null)}dispose(){for(let l=0;l<this.renderTargetsHorizontal.length;l++)this.renderTargetsHorizontal[l].dispose();for(let l=0;l<this.renderTargetsVertical.length;l++)this.renderTargetsVertical[l].dispose();this.renderTargetBright.dispose();for(let l=0;l<this.separableBlurMaterials.length;l++)this.separableBlurMaterials[l].dispose();this.compositeMaterial.dispose(),this.blendMaterial.dispose(),this._basic.dispose(),this._fsQuad.dispose()}setSize(l,r){let c=Math.round(l/2),s=Math.round(r/2);this.renderTargetBright.setSize(c,s);for(let f=0;f<this.nMips;f++)this.renderTargetsHorizontal[f].setSize(c,s),this.renderTargetsVertical[f].setSize(c,s),this.separableBlurMaterials[f].uniforms.invSize.value=new Zt(1/c,1/s),c=Math.round(c/2),s=Math.round(s/2)}render(l,r,c,s,f){l.getClearColor(this._oldClearColor),this._oldClearAlpha=l.getClearAlpha();const h=l.autoClear;l.autoClear=!1,l.setClearColor(this.clearColor,0),f&&l.state.buffers.stencil.setTest(!1),this.renderToScreen&&(this._fsQuad.material=this._basic,this._basic.map=c.texture,l.setRenderTarget(null),l.clear(),this._fsQuad.render(l)),this.highPassUniforms.tDiffuse.value=c.texture,this.highPassUniforms.luminosityThreshold.value=this.threshold,this._fsQuad.material=this.materialHighPassFilter,l.setRenderTarget(this.renderTargetBright),l.clear(),this._fsQuad.render(l);let v=this.renderTargetBright;for(let m=0;m<this.nMips;m++)this._fsQuad.material=this.separableBlurMaterials[m],this.separableBlurMaterials[m].uniforms.colorTexture.value=v.texture,this.separableBlurMaterials[m].uniforms.direction.value=Lr.BlurDirectionX,l.setRenderTarget(this.renderTargetsHorizontal[m]),l.clear(),this._fsQuad.render(l),this.separableBlurMaterials[m].uniforms.colorTexture.value=this.renderTargetsHorizontal[m].texture,this.separableBlurMaterials[m].uniforms.direction.value=Lr.BlurDirectionY,l.setRenderTarget(this.renderTargetsVertical[m]),l.clear(),this._fsQuad.render(l),v=this.renderTargetsVertical[m];this._fsQuad.material=this.compositeMaterial,this.compositeMaterial.uniforms.bloomStrength.value=this.strength,this.compositeMaterial.uniforms.bloomRadius.value=this.radius,this.compositeMaterial.uniforms.bloomTintColors.value=this.bloomTintColors,l.setRenderTarget(this.renderTargetsHorizontal[0]),l.clear(),this._fsQuad.render(l),this._fsQuad.material=this.blendMaterial,this.copyUniforms.tDiffuse.value=this.renderTargetsHorizontal[0].texture,f&&l.state.buffers.stencil.setTest(!0),this.renderToScreen?(l.setRenderTarget(null),this._fsQuad.render(l)):(l.setRenderTarget(c),this._fsQuad.render(l)),l.setClearColor(this._oldClearColor,this._oldClearAlpha),l.autoClear=h}_getSeparableBlurMaterial(l){const r=[],c=l/3;for(let s=0;s<l;s++)r.push(.39894*Math.exp(-.5*s*s/(c*c))/c);return new Ra({defines:{KERNEL_RADIUS:l},uniforms:{colorTexture:{value:null},invSize:{value:new Zt(.5,.5)},direction:{value:new Zt(.5,.5)},gaussianCoefficients:{value:r}},vertexShader:`

				varying vec2 vUv;

				void main() {

					vUv = uv;
					gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

				}`,fragmentShader:`

				#include <common>

				varying vec2 vUv;

				uniform sampler2D colorTexture;
				uniform vec2 invSize;
				uniform vec2 direction;
				uniform float gaussianCoefficients[KERNEL_RADIUS];

				void main() {

					float weightSum = gaussianCoefficients[0];
					vec3 diffuseSum = texture2D( colorTexture, vUv ).rgb * weightSum;

					for ( int i = 1; i < KERNEL_RADIUS; i ++ ) {

						float x = float( i );
						float w = gaussianCoefficients[i];
						vec2 uvOffset = direction * invSize * x;
						vec3 sample1 = texture2D( colorTexture, vUv + uvOffset ).rgb;
						vec3 sample2 = texture2D( colorTexture, vUv - uvOffset ).rgb;
						diffuseSum += ( sample1 + sample2 ) * w;

					}

					gl_FragColor = vec4( diffuseSum, 1.0 );

				}`})}_getCompositeMaterial(l){return new Ra({defines:{NUM_MIPS:l},uniforms:{blurTexture1:{value:null},blurTexture2:{value:null},blurTexture3:{value:null},blurTexture4:{value:null},blurTexture5:{value:null},bloomStrength:{value:1},bloomFactors:{value:null},bloomTintColors:{value:null},bloomRadius:{value:0}},vertexShader:`

				varying vec2 vUv;

				void main() {

					vUv = uv;
					gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );

				}`,fragmentShader:`

				varying vec2 vUv;

				uniform sampler2D blurTexture1;
				uniform sampler2D blurTexture2;
				uniform sampler2D blurTexture3;
				uniform sampler2D blurTexture4;
				uniform sampler2D blurTexture5;
				uniform float bloomStrength;
				uniform float bloomRadius;
				uniform float bloomFactors[NUM_MIPS];
				uniform vec3 bloomTintColors[NUM_MIPS];

				float lerpBloomFactor( const in float factor ) {

					float mirrorFactor = 1.2 - factor;
					return mix( factor, mirrorFactor, bloomRadius );

				}

				void main() {

					// 3.0 for backwards compatibility with previous alpha-based intensity
					vec3 bloom = 3.0 * bloomStrength * (
						lerpBloomFactor( bloomFactors[ 0 ] ) * bloomTintColors[ 0 ] * texture2D( blurTexture1, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 1 ] ) * bloomTintColors[ 1 ] * texture2D( blurTexture2, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 2 ] ) * bloomTintColors[ 2 ] * texture2D( blurTexture3, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 3 ] ) * bloomTintColors[ 3 ] * texture2D( blurTexture4, vUv ).rgb +
						lerpBloomFactor( bloomFactors[ 4 ] ) * bloomTintColors[ 4 ] * texture2D( blurTexture5, vUv ).rgb
					);

					float bloomAlpha = max( bloom.r, max( bloom.g, bloom.b ) );
					gl_FragColor = vec4( bloom, bloomAlpha );

				}`})}}Lr.BlurDirectionX=new Zt(1,0);Lr.BlurDirectionY=new Zt(0,1);function h3(){return new Bh({name:"SanitizeShader",uniforms:{tDiffuse:{value:null}},vertexShader:`
      varying vec2 vUv;
      void main() {
        vUv = uv;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }`,fragmentShader:`
      uniform sampler2D tDiffuse;
      varying vec2 vUv;
      // By the exponent bits: GLSL ES does not require isnan or isinf to work,
      // and a compiler that assumes no NaNs folds both to false.
      bool bad(float v) { return (floatBitsToUint(v) & 0x7f800000u) == 0x7f800000u || abs(v) > 1.0e4; }
      void main() {
        vec4 c = texture2D(tDiffuse, vUv);
        if (bad(c.r) || bad(c.g) || bad(c.b) || bad(c.a)) c = vec4(0.0, 0.0, 0.0, 1.0);
        gl_FragColor = vec4(min(c.rgb, vec3(64.0)), c.a);
      }`})}const yu={value:null};function Dp(o){yu.value||(yu.value=Ky(o))}function d3(o){const l=o,r=l._overrideVisibility.bind(o);l._overrideVisibility=()=>{r(),l.scene.traverse(c=>{c.userData.noOcclusion&&c.visible&&(c.visible=!1,l._visibilityCache.push(c))})}}function m3(o){const l={get value(){return yu.value?1:0}};o.onBeforeCompile=r=>{r.uniforms.foliageMask=yu,r.uniforms.foliageMaskOn=l,r.vertexShader=r.vertexShader.replace("#include <common>",`#include <common>
attribute float aLeafCard;
varying vec2 vCardUv;
varying float vLeafCard;`).replace("#include <begin_vertex>",`#include <begin_vertex>
vCardUv = uv; vLeafCard = aLeafCard;`),r.fragmentShader=r.fragmentShader.replace("void main() {",`uniform sampler2D foliageMask;
uniform float foliageMaskOn;
varying vec2 vCardUv;
varying float vLeafCard;
void main() {`).replace("#include <normal_fragment_begin>",`#include <normal_fragment_begin>
if (foliageMaskOn > 0.5 && vLeafCard > 0.5 && texture2D(foliageMask, vCardUv).a < 0.45) discard;`)},o.needsUpdate=!0}const sl=500,p3=as.tileLoadM,v3=300,g3=2;function Hs(o,l){const r=Math.sin(o.rotationRadians),c=Math.cos(o.rotationRadians),s=(l.x_km-o.origin.x_km)*1e3,f=(l.y_km-o.origin.y_km)*1e3,h=s*c+f*r,v=-s*r+f*c;return[Math.floor(h/sl),Math.floor(v/sl)]}function xu(o,l){return`${o},${l}`}function uh(o,l,r){const c=Math.max(o*sl-r.x,0,r.x-(o+1)*sl),s=Math.max(l*sl-r.z,0,r.z-(l+1)*sl);return Math.hypot(c,s)}const Th={log:!1};class y3{constructor(l,r,c,s=p3){this.index=l,this.load=r,this.onDetail=c,this.loadM=s}group=new Aa;tiles=new Map;fetching=0;disposed=!1;lastCamera=null;update(l,r){if(this.disposed)return;this.lastCamera=l.clone();const c=performance.now(),s=Math.ceil((this.loadM+sl)/sl),f=Math.floor(l.x/sl),h=Math.floor(l.z/sl);for(let d=h-s;d<=h+s;d+=1)for(let x=f-s;x<=f+s;x+=1){if(uh(x,d,l)>this.loadM)continue;const b=xu(x,d);this.tiles.has(b)||this.tiles.set(b,{column:x,row:d,state:"idle",scene:null,build:null,layer:null})}const v=[...this.tiles.values()].map(d=>({tile:d,distance:uh(d.column,d.row,l)}));v.sort((d,x)=>d.distance-x.distance);let m=0;for(const{tile:d}of v)(d.state==="fetching"||d.state==="ready"||d.state==="building"||d.state==="mounted")&&(m+=1);for(const{tile:d,distance:x}of v){if(x>this.loadM+v3){d.state!=="idle"&&d.state!=="empty"&&d.state!=="failed"&&(m-=1),this.drop(d);continue}if(d.state==="idle"&&x<=this.loadM&&this.fetching<g3&&m<as.maxTiles&&(this.fetch(d),m+=1),d.state==="ready"){const b=performance.now();d.build=Rp(d.scene),Th.log&&console.log(`[tiles] begin ${d.column},${d.row} ${(performance.now()-b).toFixed(0)}ms`),d.scene=null,d.state="building"}if(d.state==="building"&&d.build){const b=r-(performance.now()-c);if(b>0){const T=performance.now();d.build.step(b),Th.log&&console.log(`[tiles] step ${d.column},${d.row} ${(performance.now()-T).toFixed(1)}ms progress ${d.build.progress.toFixed(2)}`)}d.build.done&&this.mount(d,d.build.layer)}}}tick(l,r,c){for(const s of this.tiles.values())s.layer?.update(l,r,c)}summary(){const l={};for(const r of this.tiles.values())l[r.state]=(l[r.state]??0)+1;return l}pending(){let l=0;for(const r of this.tiles.values())(r.state==="fetching"||r.state==="ready"||r.state==="building"||r.state==="idle"&&this.lastCamera&&uh(r.column,r.row,this.lastCamera)<=this.loadM)&&(l+=1);return l}dispose(){this.disposed=!0;for(const l of this.tiles.values())this.drop(l);this.tiles.clear()}fetch(l){l.state="fetching",this.fetching+=1,this.load(this.index,l.column,l.row).then(r=>{if(this.disposed)return;const c=r.meshes.length===0&&r.instances.every(s=>s.count===0);c||Dp(r.textures),l.scene=c?null:r,l.state=c?"empty":"ready"}).catch(()=>{this.disposed||(l.state="failed")}).finally(()=>{this.fetching-=1})}mount(l,r){if(!r){l.state="empty",l.build=null;return}l.layer=r,l.build=null,l.state="mounted",this.group.add(r.group),this.onDetail(l.column,l.row,!0)}drop(l){l.build&&(l.build.cancel(),l.build=null),l.layer&&(this.group.remove(l.layer.group),l.layer.dispose(),l.layer=null,this.onDetail(l.column,l.row,!1)),(l.state==="mounted"||l.state==="building"||l.state==="ready")&&(l.state="idle"),l.scene=null}}const Xc={"xiang-zhang":{form:"Rounded",leaf:4218688,bark:7302505,height:14,crown:6.8,clear:.3},"yin-xing":{form:"Fan",leaf:6254918,bark:8157556,height:16,crown:6.2,clear:.44},"wu-tong":{form:"Open",leaf:6648159,bark:9078915,height:16,crown:7.5,clear:.45},"huai-shu":{form:"Rounded",leaf:5992013,bark:7828591,height:13,crown:6.8,clear:.34},"yu-shu":{form:"Rounded",leaf:5992276,bark:7433318,height:16,crown:7.2,clear:.36},"gui-hua":{form:"Oval",leaf:3626048,bark:7236456,height:6,crown:2.8,clear:.26},"xue-song":{form:"Layered",leaf:5991012,bark:6972767,height:16,crown:5.5,clear:.18},"liu-shu":{form:"Weeping",leaf:7438424,bark:6907230,height:11,crown:6.2,clear:.28},"song-shu":{form:"Irregular",leaf:5071686,bark:7103579,height:12.5,crown:5.2,clear:.35},"shui-shan":{form:"Conical",leaf:6909539,bark:7630185,height:24,crown:3,clear:.62},"ci-huai":{form:"Rounded",leaf:6320993,bark:7631212,height:13,crown:5.5,clear:.4},"rong-shu":{form:"Banyan",leaf:4613450,bark:7630955,height:14,crown:10,clear:.24},"tao-shu":{form:"Vase",leaf:5401688,bark:7959404,height:5,crown:3.5,clear:.3},"sha-shu":{form:"Conical",leaf:4349017,bark:6643804,height:18,crown:2.9,clear:.4},"he-huan":{form:"Umbrella",leaf:6976088,bark:7433575,height:11,crown:6.2,clear:.42},"yang-shu":{form:"Fastigiate",leaf:6583131,bark:7828591,height:21,crown:3,clear:.18},"bai-la":{form:"Rounded",leaf:5863760,bark:7565163,height:15,crown:6,clear:.36},"long-bai":{form:"Fastigiate",leaf:4549728,bark:7103582,height:10,crown:1.8,clear:.14},"zi-wei":{form:"Vase",leaf:5071676,bark:7564648,height:5.5,crown:2.8,clear:.2},"luan-shu":{form:"Rounded",leaf:7108928,bark:7827818,height:11,crown:5.8,clear:.32},"yu-lan":{form:"Oval",leaf:5336132,bark:9012866,height:8.5,crown:4.1,clear:.24},"bai-hua":{form:"Open",leaf:5796436,bark:9671052,height:10.5,crown:3.9,clear:.38},"hu-yang":{form:"Open",leaf:6779216,bark:8156009,height:11.5,crown:5.5,clear:.3},"sha-zao":{form:"Rounded",leaf:7107935,bark:7103837,height:6,crown:3.4,clear:.2},"zong-lu":{form:"Palm",leaf:5073989,bark:6641481,height:6,crown:3.1,clear:.8},"pu-kui":{form:"Palm",leaf:5600069,bark:7564387,height:9,crown:4.8,clear:.82},"da-wang-ye":{form:"Palm",leaf:5405003,bark:9012866,height:16,crown:8,clear:.84},"ye-zi":{form:"Palm",leaf:6127173,bark:7959402,height:12.5,crown:7,clear:.86},"mu-ma-huang":{form:"Conical",leaf:4940118,bark:7563615,height:17,crown:4,clear:.4},zhu:{form:"Bamboo",leaf:5402948,bark:7110733,height:8,crown:2.3,clear:.35},"lu-wei":{form:"Reed",leaf:6123339,bark:9011297,height:2.9,crown:1.2,clear:.1},"hong-shu":{form:"Shrub",leaf:3955012,bark:6904656,height:3.8,crown:2.2,clear:.25},"sha-ji":{form:"Shrub",leaf:6779227,bark:6642514,height:2.9,crown:1.8,clear:.12},"suo-suo":{form:"Shrub",leaf:6122071,bark:7828329,height:2.8,crown:2.1,clear:.1},"dian-zhuang":{form:"Cushion",leaf:4940621,bark:7761765,height:.4,crown:.5,clear:0}},j1=[["huai-shu",32],["wu-tong",28],["xiang-zhang",14],["yin-xing",9],["bai-la",9],["yang-shu",8]],x3={ChinesePlane:"wu-tong",Ginkgo:"yin-xing",Cedar:"xue-song",Bamboo:"zhu",Willow:"liu-shu",chinesePlane:"wu-tong",ginkgo:"yin-xing",cedar:"xue-song",bamboo:"zhu",willow:"liu-shu"};function ba(o,l=0,r=0){const c=Math.sin(o*12.9898+l*78.233+r*37.719)*43758.5453;return c-Math.floor(c)}function w3(o){return o&&x3[o]||"huai-shu"}function b3(o,l,r){const c=o&&o.length?o.filter(([v])=>Xc[v]):j1,s=c.length?c:j1,f=s.reduce((v,[,m])=>v+m,0);let h=ba(l,r,5.1)*f;for(const[v,m]of s){if(h<m)return v;h-=m}return s[s.length-1][0]}function F1(o){const l=Xc[o]??Xc["huai-shu"];return{height:l.height,crown:l.crown*.5}}function nl(o,l,r){const c=o>>16&255,s=o>>8&255,f=o&255,h=v=>Math.max(0,Math.min(255,Math.round(v)));return h(c*l*(1+.1*r))<<16|h(s*l)<<8|h(f*l*(1-.16*r))}const Zn=(1+Math.sqrt(5))/2,kp=[[-1,Zn,0],[1,Zn,0],[-1,-Zn,0],[1,-Zn,0],[0,-1,Zn],[0,1,Zn],[0,-1,-Zn],[0,1,-Zn],[Zn,0,-1],[Zn,0,1],[-Zn,0,-1],[-Zn,0,1]].map(o=>{const l=Math.hypot(o[0],o[1],o[2]);return[o[0]/l,o[1]/l,o[2]/l]}),Up=[[0,11,5],[0,5,1],[0,1,7],[0,7,10],[0,10,11],[1,5,9],[5,11,4],[11,10,2],[10,7,6],[7,1,8],[3,9,4],[3,4,2],[3,2,6],[3,6,8],[3,8,9],[4,9,5],[2,4,11],[6,2,10],[8,6,7],[9,8,1]];function wu(o){const l=Math.hypot(o[0],o[1],o[2])||1;return[o[0]/l,o[1]/l,o[2]/l]}const Zl=kp.map(o=>o.slice()),Op=[];{const o=new Map,l=(r,c)=>{const s=r<c?`${r}_${c}`:`${c}_${r}`;let f=o.get(s);return f===void 0&&(Zl.push(wu([(Zl[r][0]+Zl[c][0])/2,(Zl[r][1]+Zl[c][1])/2,(Zl[r][2]+Zl[c][2])/2])),f=Zl.length-1,o.set(s,f)),f};for(const[r,c,s]of Up){const f=l(r,c),h=l(c,s),v=l(s,r);Op.push([r,f,v],[f,c,h],[v,h,s],[f,h,v])}}function vo(o,l,r,c,s,f,h,v,m,d,x,b=!0){const T=b?Zl:kp,A=b?Op:Up,R=T.map((j,P)=>{const k=ba(v,P,1.7)*2-1,_=ba(v,P,8.3)*2-1,$=1+x*(.7*k+(b?.35*_:0));return[l+j[0]*s*$,r+j[1]*f*$,c+j[2]*h*$]}),L=Math.max(s,f,h),S=T.map(j=>wu([j[0]/s*L,j[1]/f*L,j[2]/h*L]));for(let j=0;j<A.length;j+=1){const[P,k,_]=A[j],$=[(T[P][0]+T[k][0]+T[_][0])/3,(T[P][1]+T[k][1]+T[_][1])/3,(T[P][2]+T[k][2]+T[_][2])/3],Z=wu([$[0]/s*L,$[1]/f*L,$[2]/h*L]),le=.46+.54*(.5+.5*Z[1]),W=.96+.08*ba(v,j,3.3),J=nl(m,W,(ba(v,j,9.1)-.5)*.25);o.triSmooth?o.triSmooth(R[P],R[k],R[_],S[P],S[k],S[_],J,d*le):o.tri(R[P],R[k],R[_],Z,J,d*le)}}function q1(o,l,r,c,s,f,h,v,m){const d=[];for(let T=0;T<m;T+=1){const A=T/m*Math.PI*2,R=f*(.78+.44*ba(h,T,2.2));d.push([l+Math.cos(A)*R,r+(ba(h,T,4.4)-.5)*(s-r)*.18,c+Math.sin(A)*R])}const x=[l,s,c],b=[l,r-(s-r)*.1,c];for(let T=0;T<m;T+=1){const A=d[T],R=d[(T+1)%m],L=(T+.5)/m*Math.PI*2,S=wu([Math.cos(L)*.7,.55,Math.sin(L)*.7]),j=.92+.16*ba(h,T,6.6);o.tri(x,R,A,S,nl(v,j*.78,.6),1),o.tri(b,A,R,[S[0],-.7,S[2]],nl(v,.5,.6),.55)}}function G1(o,l,r,c,s,f,h){const m=[],d=[];for(let x=0;x<4;x+=1){const b=x/4*Math.PI*2+.4;m.push([l+Math.cos(b)*f,r,c+Math.sin(b)*f]),d.push([l+Math.cos(b)*f*.72,s,c+Math.sin(b)*f*.72])}for(let x=0;x<4;x+=1){const b=(x+1)%4,T=(x+.5)/4*Math.PI*2+.4,A=[Math.cos(T),0,Math.sin(T)];o.tri(m[x],m[b],d[b],A,h,.9),o.tri(m[x],d[b],d[x],A,h,.9)}}function M3(o,l,r,c,s,f,h,v){const m=Xc[h]??Xc["huai-shu"],d=.84+.3*ba(v,1.3,7.7),x=ba(v,2.9,1.1)*2-1,b=nl(m.leaf,1*d,x),T=nl(m.bark,.9,0),A=Math.floor(v*1e6),R=Math.min(.7,Math.max(.05,m.clear)),L=r+s*R,S=s*(1-R),j=Math.max(f*.09,s*.022),P=_=>G1(o,l,r,c,_,j,T),k=m.form;if(k==="Conical"||k==="Layered"){const _=k==="Layered"?4:3,$=k==="Layered"?1.2:.8;P(L+S*.15);for(let Z=0;Z<_;Z+=1){const le=Z/_,W=(Z+1.35)/_,J=f*$*(1-le*.82);q1(o,l,L+S*le*.92,c,L+S*Math.min(1,W),J,A+Z,b,7)}}else if(k==="Fastigiate")P(L),vo(o,l,L+S*.3,c,f*.62,S*.32,f*.62,A,b,1,.16),vo(o,l,L+S*.7,c,f*.52,S*.32,f*.52,A+1,b,1,.16);else if(k==="Umbrella")P(L+S*.3),vo(o,l,L+S*.68,c,f*1.12,S*.26,f*1.12,A,b,1,.14),vo(o,l+f*.4,L+S*.55,c-f*.2,f*.6,S*.2,f*.6,A+1,b,1,.14);else if(k==="Weeping")P(L+S*.2),vo(o,l,L+S*.58,c,f*.95,S*.34,f*.95,A,b,1,.14),vo(o,l,L+S*.28,c,f*.86,S*.34,f*.86,A+1,nl(b,.94,.2),.95,.2);else if(k==="Palm"){const _=r+s*.84;G1(o,l,r,c,_,Math.max(s*.017,.08*f),nl(T,1.5,0));const $=f*1.05;for(let Z=0;Z<2;Z+=1){const le=Z===0?9:6,W=$*(Z===0?1:.62),J=Z===0?-s*.075:s*.03;for(let ye=0;ye<le;ye+=1){const Me=ye/le*Math.PI*2+ba(A,ye,1.1)+Z*.4,G=W*(Z===0?.26:.2),N=[l+Math.cos(Me)*W,_+J,c+Math.sin(Me)*W],se=[l+Math.cos(Me)*W*.5,_+s*.035,c+Math.sin(Me)*W*.5],ne=[se[0]+Math.cos(Me+1.5708)*G,se[1],se[2]+Math.sin(Me+1.5708)*G],U=[se[0]+Math.cos(Me-1.5708)*G,se[1],se[2]+Math.sin(Me-1.5708)*G],K=[l,_+s*.01,c],B=nl(b,.85+.2*ba(A,ye,2.2),0);o.tri(K,ne,se,[0,1,.2],B,1),o.tri(K,se,U,[0,1,.2],B,1),o.tri(se,ne,N,[0,.8,.3],B,.95),o.tri(se,N,U,[0,.8,.3],B,.95)}}}else if(k==="Bamboo")for(let _=0;_<3;_+=1){const $=ba(A,_,8.1)*Math.PI*2;vo(o,l+Math.cos($)*f*.35,r+s*(.55+.1*_),c+Math.sin($)*f*.35,f*.55,s*.36,f*.55,A+_,b,1,.2)}else if(k==="Reed")for(let _=0;_<2;_+=1)q1(o,l+(_-.5)*f*.5,r,c,r+s*(.9-.1*_),f*.7,A+_,nl(b,1.1,.3),5);else if(k==="Shrub"||k==="Cushion")vo(o,l,r+s*.42,c,f*1,s*.42,f*1,A,b,1,.2),k==="Shrub"&&vo(o,l+f*.5,r+s*.35,c+f*.3,f*.7,s*.35,f*.7,A+1,b,1,.2);else{const _=k==="Open"||k==="Irregular",$=k==="Oval"?1.25:k==="Fan"?1.1:1,Z=k==="Banyan"?1.15:1;P(L+S*.3),vo(o,l,L+S*.52,c,f*1.05*Z,S*.44*$,f*1.05*Z,A,b,1,_?.22:.17);const le=_?3:2;for(let W=0;W<le;W+=1){const J=ba(A,W,3.9)*Math.PI*2,ye=f*(.45+.25*ba(A,W,4.1)),Me=L+S*(.4+.35*ba(A,W,5.7)),G=f*(.48+.2*ba(A,W,6.3));vo(o,l+Math.cos(J)*ye,Me,c+Math.sin(J)*ye,G,S*.26,G,A+3+W,nl(b,.94+.12*ba(A,W,2.5),0),1,.2,!1)}}}const S3=0,T3=1,V1=2,C3=3,Ch=4,fh=8;function Bp(o){return{roofM:0,startM:0,storeyM:3,shopM:0,wall:o,baseBand:o,baseN:0,topBand:o,topN:0,unitW:3.6,kind:Ch,window:[0,0,0,0],balcony:[0,0,0],moduleM:0,glass:[.1,.12,.14],glassKind:0,frame:[.3,.3,.3],trim:o,skin:0,flags:0,weather:.4,crown:0,terracotta:!1,roof:[.17,.165,.152],solar:!1,podiumFloors:0,podiumStoreyM:3,setbackM:0,podiumUnitW:3.6,podiumKind:Ch,podiumWindow:[0,0,0,0]}}function _3(o){return{...o,storeyM:o.podiumStoreyM,unitW:o.podiumUnitW,kind:o.podiumKind,window:o.podiumWindow,balcony:[0,0,0],podiumFloors:0}}function K1(o){return{...o,shopM:0}}function z3(o){const l=Math.max(o.length,1),r=new Float32Array(l*fh*4);o.forEach(({look:s,storeys:f},h)=>{const v=h*fh*4,m=(d,x,b,T,A)=>{r.set([x,b,T,A],v+d*4)};m(0,s.wall[0],s.wall[1],s.wall[2],s.storeyM),m(1,s.baseBand[0],s.baseBand[1],s.baseBand[2],s.baseN+256*f),m(2,s.topBand[0],s.topBand[1],s.topBand[2],s.topN),m(3,s.unitW,s.window[0],s.window[1],s.kind),m(4,s.window[2],s.window[3],s.balcony[0],s.balcony[1]),m(5,s.glass[0],s.glass[1],s.glass[2],s.moduleM),m(6,s.frame[0],s.frame[1],s.frame[2],s.skin*8+s.flags),m(7,s.shopM,s.weather,s.glassKind,s.balcony[2])});const c=new ha(r,fh,l,Qn,rp);return c.colorSpace=Rh,c.magFilter=qs,c.minFilter=qs,c.generateMipmaps=!1,c.flipY=!1,c.needsUpdate=!0,c}const A3=`
attribute float aBld;
attribute vec2 aFace;
varying float vBld;
varying vec2 vFace;
`,E3=`
vBld = aBld;
vFace = aFace;
`,R3=`
uniform sampler2D uMassLook;
varying float vBld;
varying vec2 vFace;

vec4 mLook(int row, int texel) { return texelFetch(uMassLook, ivec2(texel, row), 0); }
float mHash(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return fract((p.x + p.y) * p.z);
}
float mNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mHash(vec3(i, 1.0)), mHash(vec3(i + vec2(1.0, 0.0), 1.0)), f.x),
             mix(mHash(vec3(i + vec2(0.0, 1.0), 1.0)), mHash(vec3(i + vec2(1.0, 1.0), 1.0)), f.x), f.y);
}
// 1 inside [a, b], integrated over a pixel of width w.
float mBox(float x, float a, float b, float w) {
  return clamp((x - a) / w + 0.5, 0.0, 1.0) * clamp((b - x) / w + 0.5, 0.0, 1.0);
}
// The same box repeating every 'period': once a pixel spans a good part of the
// period the position inside it is noise, so it fades to the box's share.
float mBoxP(float x, float a, float b, float w, float period) {
  float mean = clamp((b - a) / period, 0.0, 1.0);
  return mix(mBox(x, a, b, w), mean, smoothstep(0.2 * period, 0.8 * period, w));
}
// Lines of half-width hw every 'period', fading to their share.
float mLines(float x, float period, float hw, float w) {
  float d = abs(fract(x / period + 0.5) - 0.5) * period;
  float line = clamp((hw + w * 0.5 - d) / max(w, 1e-4), 0.0, 1.0);
  return mix(line, min(1.0, 2.0 * hw / period), smoothstep(0.25 * period, 0.7 * period, w));
}

// What is seen through one window: the room's mean, or a curtain or blind of
// this window's own. 'pix' is the pixel's size relative to the window, 0..1+.
vec3 mWindowInside(vec2 cell, float gu, float gv, float office, float pix, vec3 roomMean) {
  float g2 = mHash(vec3(cell, 3.0));
  float g3 = mHash(vec3(cell, 5.0));
  float g4 = mHash(vec3(cell, 7.0));
  float du = 0.04 + pix;
  float curtain = 0.0;
  vec3 curtainC = vec3(0.0);
  if (office > 0.5) {
    if (g2 < 0.45) {
      float f = 0.15 + 0.85 * g3;
      curtain = smoothstep(1.0 - f - du, 1.0 - f + du, gv);
      curtainC = vec3(0.45, 0.45, 0.43);
    }
  } else if (g2 < 0.30) {
    curtain = 0.0;
  } else if (g2 < 0.68) {
    float f = 0.25 + 0.75 * g3;
    curtain = 0.82 * (g4 < 0.5 ? smoothstep(f + du, f - du, gu) : smoothstep(1.0 - f - du, 1.0 - f + du, gu));
    curtainC = vec3(0.62, 0.60, 0.55);
  } else if (g2 < 0.9) {
    float f = 0.3 + 0.7 * g3;
    curtain = smoothstep(f * 0.5 + du, f * 0.5 - du, gu) + smoothstep(1.0 - f * 0.5 - du, 1.0 - f * 0.5 + du, gu);
    curtainC = g4 < 0.3 ? vec3(0.42, 0.33, 0.22) : g4 < 0.55 ? vec3(0.22, 0.26, 0.33) : g4 < 0.8 ? vec3(0.55, 0.50, 0.40) : vec3(0.26, 0.16, 0.12);
  } else {
    float f = 0.2 + 0.8 * g3;
    curtain = smoothstep(1.0 - f - du, 1.0 - f + du, gv);
    curtainC = vec3(0.56, 0.54, 0.50);
  }
  curtain = clamp(curtain, 0.0, 1.0);
  return mix(roomMean, curtainC * uInteriorLightM * 1.6, curtain);
}
// The share of a window a curtain covers, and its mean colour, over all windows.
vec3 mWindowMean(float office, vec3 roomMean) {
  float cover = office > 0.5 ? 0.26 : 0.40;
  vec3 curtainMean = (office > 0.5 ? vec3(0.45, 0.45, 0.43) : vec3(0.50, 0.46, 0.40)) * uInteriorLightM * 1.6;
  return mix(roomMean, curtainMean, cover);
}
`,N3=`
float massGlass = 0.0;
float massRough = 0.92;
vec3 massEmit = vec3(0.0);
vec3 massF0 = vec3(0.04);
float massTone = 1.0;
#include <color_fragment>
float wallness = 1.0 - smoothstep(0.35, 0.7, abs(vMassNormal.y));
float hM = (vMassWorld.y - vBase) / uMetre;
float seedKind = floor(vSeed);
float seed = fract(vSeed);
if (vBld > -0.5 && wallness > 0.01) {
  int bi = int(vBld + 0.5);
  vec4 t0 = mLook(bi, 0);
  vec4 t1 = mLook(bi, 1);
  vec4 t2 = mLook(bi, 2);
  vec4 t3 = mLook(bi, 3);
  vec4 t4 = mLook(bi, 4);
  vec4 t5 = mLook(bi, 5);
  vec4 t6 = mLook(bi, 6);
  vec4 t7 = mLook(bi, 7);
  float storeyM = max(t0.a, 2.4);
  float baseN = mod(t1.a, 256.0);
  float total = floor(t1.a / 256.0);
  float topN = t2.a;
  float unitW = max(t3.x, 1.0);
  int lookKind = int(t3.w + 0.5);
  float shopM = t7.x;
  float weather = t7.y;
  int glassKind = int(t7.z + 0.5);
  int skinFlags = int(t6.a + 0.5);
  int flags = skinFlags - (skinFlags / 8) * 8;
  bool surround = (flags - (flags / 2) * 2) == 1;
  bool slabBand = ((flags / 2) - (flags / 4) * 2) == 1;
  bool office = glassKind >= 2;
  vec3 trimC = mix(t0.rgb, vec3(0.70, 0.70, 0.67), 0.35);

  // Which flat, and where in it: the wall is cut into whole flats, mirrored at
  // every second, as the detail cuts it.
  float L = max(vFace.y / uMetre, 0.5);
  float u = vFace.x / uMetre;
  float units = max(floor(L / unitW + 0.5), 1.0);
  float U = u * units * unitW / L;
  float k = floor(U / unitW);
  float x = U - k * unitW;
  if (mod(k, 2.0) > 0.5) x = unitW - x;
  float fw = max(fwidth(U), 1e-4);
  float fh = max(fwidth(hM), 1e-4);

  bool shop = shopM > 0.5 && hM < shopM;
  float hh = shopM > 0.5 ? hM - shopM : hM;
  float fl = floor(hh / storeyM);
  float ml = hh - fl * storeyM;
  float fadeCell = smoothstep(0.12 * unitW, 0.4 * unitW, fw);
  float fadeCellY = smoothstep(0.12 * storeyM, 0.4 * storeyM, fh);
  float fadeAny = max(fadeCell, fadeCellY);

  // The body colour, by storey: the base band, the body, the top band.
  vec3 wallC = t0.rgb;
  float inBase = (1.0 - smoothstep(baseN - 0.02 - fh / storeyM, baseN + 0.02 + fh / storeyM, hh / storeyM)) * step(0.5, baseN);
  float inTop = smoothstep(total - topN - 0.02 - fh / storeyM, total - topN + 0.02 + fh / storeyM, hh / storeyM) * step(0.5, topN);
  wallC = mix(wallC, t1.rgb, inBase);
  wallC = mix(wallC, t2.rgb, inTop);
  if (shop) wallC = t1.rgb;
  // Plant, parapets and gables have no design: they keep their own colour.
  if (lookKind == 4) wallC = diffuseColor.rgb;
  // Patch repairs and fading leave the paint a few per cent off from flat to flat.
  float patchN = mNoise(vec2(U * 0.23 + t0.a * 3.1, hh * 0.11 + t3.x)) - 0.5;
  float blotch = mNoise(vMassWorld.xz / uMetre * 0.31 + hM * 0.27) - 0.5;
  float wallTone = 1.0 + (0.05 + 0.07 * weather) * blotch + 0.07 * patchN;
  vec3 colour = wallC * wallTone;
  float rough = 0.9;

  float glassCov = 0.0;     // reflective glass, any kind
  float emitCov = 0.0;      // glass with a room behind it
  vec3 inside = vec3(0.0);
  vec3 roomMean = vec3(0.55, 0.52, 0.47) * uInteriorLightM * 0.55;

  if (lookKind == 4) {
    // No windows: shed, plant, parapet. Profiled cladding gets its ribs.
    float ribs = mLines(U, 0.3, 0.02, fw);
    colour *= 1.0 - 0.10 * ribs * step(1.5, seedKind) * (1.0 - step(2.5, seedKind));
  } else if (shop) {
    // The shop storey: piers, a lit shop window, a fascia sign, a stall riser,
    // and a roller shutter down in some bays.
    float cellId = mHash(vec3(k, fl, t0.a * 7.0));
    float shut = step(0.80, cellId);
    float pierW = 0.45;
    float win = mBoxP(x, pierW, unitW - pierW, fw, unitW) * mBoxP(hM, 0.55, min(3.35, shopM - 0.9), fh, shopM);
    float fascia = mBoxP(hM, min(3.45, shopM - 0.85), shopM - 0.12, fh, shopM);
    vec3 signC = mix(vec3(0.62, 0.10, 0.08), vec3(0.08, 0.20, 0.45), step(0.5, mHash(vec3(k, 3.0, t0.a))));
    signC = mix(signC, vec3(0.74, 0.70, 0.60), step(0.7, mHash(vec3(k, 5.0, t0.a * 3.0))));
    colour = mix(colour, mix(signC, wallC, fadeCell) * 0.9, fascia * (1.0 - 0.5 * fadeCell));
    vec3 shutter = vec3(0.42, 0.43, 0.42);
    colour = mix(colour, mix(shutter, wallC, fadeCell), win * shut);
    float lit = mix(0.35 + 0.65 * mHash(vec3(k, 11.0, t0.a)), 0.62, fadeCell);
    inside = vec3(1.0, 0.88, 0.68) * uInteriorLightM * 1.5 * lit;
    glassCov = win * (1.0 - shut);
    emitCov = glassCov;
  } else if (lookKind == 1) {
    // Curtain wall: mullions at the module, a transom at every slab, a dark
    // spandrel under the vision glass.
    float module = max(t5.w, 0.6);
    float mull = max(mLines(U, module, 0.035, fw), mLines(hh, storeyM, 0.035, fh));
    glassCov = 1.0 - mull;
    colour = mix(colour, t6.rgb, mull);
    float vision = mBoxP(ml, 0.9, storeyM - 0.04, fh, storeyM);
    emitCov = glassCov * vision;
    float pix = fw / module;
    vec2 cell = vec2(floor(U / module), fl) + t0.a * 31.0;
    float gu = fract(U / module);
    float gv = clamp((ml - 0.9) / max(storeyM - 0.9, 0.5), 0.0, 1.0);
    inside = mix(mWindowInside(cell, gu, gv, 1.0, pix, roomMean), mWindowMean(1.0, roomMean), smoothstep(0.15, 0.6, pix));
    // Pane to pane the coating reads a little differently: a tilt, a sky patch.
    // A few per cent: at a fifth, a tower's glass was a patchwork and its grid was lost in it.
    massTone = mix(0.94 + 0.12 * mHash(vec3(cell, 13.0)), 1.0, smoothstep(0.15, 0.6, pix));
    // Upper floors take more sky.
    massTone *= mix(0.9, 1.12, smoothstep(0.0, 60.0, hM));
  } else {
    // Punched windows: grid, ribbon and the residential window all one rule.
    float sill = t4.x;
    float head = t4.y;
    float winX = mBoxP(x, t3.y, t3.z, fw, unitW);
    float winY = mBoxP(ml, sill, head, fh, storeyM);
    glassCov = winX * winY;
    emitCov = glassCov;
    float gu = clamp((x - t3.y) / max(t3.z - t3.y, 0.3), 0.0, 1.0);
    float gv = clamp((ml - sill) / max(head - sill, 0.3), 0.0, 1.0);
    float pix = fw / max(t3.z - t3.y, 0.3);
    vec2 cell = vec2(k, fl) + t0.a * 31.0;
    inside = mix(mWindowInside(cell, gu, gv, office ? 1.0 : 0.0, pix, roomMean), mWindowMean(office ? 1.0 : 0.0, roomMean), smoothstep(0.15, 0.6, pix));
    massTone = mix(0.92 + 0.16 * mHash(vec3(cell, 13.0)), 1.0, smoothstep(0.15, 0.6, pix));
    // Moulded surround and the shadowed head reveal.
    if (surround) {
      float ring = mBoxP(x, t3.y - 0.14, t3.z + 0.14, fw, unitW) * mBoxP(ml, sill - 0.16, head + 0.18, fh, storeyM);
      colour = mix(colour, trimC, clamp(ring - glassCov, 0.0, 1.0) * (1.0 - 0.4 * fadeAny));
    }
    colour *= 1.0 - 0.30 * mBoxP(x, t3.y, t3.z, fw, unitW) * mBoxP(ml, head, head + 0.1, fh, storeyM);
    // What makes one flat not the next: the tear of dirt under each sill, as
    // strong as that household's window is old, and on a block of flats the
    // air-conditioner hung beside the window by whoever lives there, or not,
    // with its own rust run. A wall of identical clean openings is a drawing.
    float life = mHash(vec3(cell, 71.0));
    float drop = sill - ml;
    float tearRun = smoothstep(0.0, 0.06, drop) * (1.0 - smoothstep(0.0, max(sill, 0.3), drop));
    float tear = mBoxP(x, t3.y - 0.04, t3.z + 0.04, fw, unitW) * tearRun * (0.35 + 0.65 * life);
    colour *= 1.0 - vec3(0.85, 0.92, 1.0) * (0.14 + 0.26 * weather) * tear * (1.0 - 0.7 * fadeAny);
    if (!office) {
      float acX0 = t3.z + 0.14;
      float room = step(acX0 + 0.86, unitW);
      float has = step(0.42, mHash(vec3(cell, 53.0))) * room;
      float acY0 = sill - 0.62 + 0.10 * life;
      float box = mBoxP(x, acX0, acX0 + 0.78, fw, unitW) * mBoxP(ml, acY0, acY0 + 0.54, fh, storeyM) * has;
      float under = mBoxP(x, acX0 - 0.03, acX0 + 0.81, fw, unitW) * mBoxP(ml, acY0 - 0.16, acY0, fh, storeyM) * has;
      float rust = mBoxP(x, acX0 + 0.10, acX0 + 0.34, fw, unitW) * has
        * smoothstep(0.0, 0.05, acY0 - 0.16 - ml) * (1.0 - smoothstep(0.0, 1.4, acY0 - 0.16 - ml));
      float seen = 1.0 - smoothstep(0.25, 0.8, fadeAny);
      vec3 casing = vec3(0.62, 0.62, 0.59) * (0.82 + 0.3 * life);
      // The fan grille: a dark disc on the casing.
      float fan = 1.0 - smoothstep(0.17, 0.21, length(vec2(x - acX0 - 0.30, ml - acY0 - 0.27)));
      casing = mix(casing, casing * 0.45, fan * (1.0 - smoothstep(0.1, 0.4, fw / 0.4)));
      colour = mix(colour, casing, box * seen * (1.0 - glassCov));
      colour *= 1.0 - 0.45 * under * seen * (1.0 - box);
      colour *= 1.0 - vec3(0.55, 0.75, 0.95) * 0.30 * rust * seen * (0.5 + weather);
    }
    // A balcony or loggia door in the flat.
    if (t4.w > 0.1) {
      float bx0 = t4.z + 0.3;
      float bx1 = t4.w - 0.3;
      float bhead = t7.w;
      float recess = mBoxP(x, t4.z, t4.w, fw, unitW) * mBoxP(ml, 0.0, bhead, fh, storeyM);
      colour *= 1.0 - 0.18 * recess;
      float door = mBoxP(x, bx0, bx1, fw, unitW) * mBoxP(ml, 1.1, bhead - 0.03, fh, storeyM);
      float dgu = clamp((x - bx0) / max(bx1 - bx0, 0.3), 0.0, 1.0);
      vec3 doorIn = mix(mWindowInside(cell + 5.0, dgu, 0.5, 0.0, fw / max(bx1 - bx0, 0.3), roomMean), mWindowMean(0.0, roomMean), smoothstep(0.15, 0.6, fw / max(bx1 - bx0, 0.3)));
      float gcOld = glassCov;
      glassCov = clamp(glassCov + door, 0.0, 1.0);
      inside = (inside * gcOld + doorIn * door) / max(glassCov, 1e-3);
      emitCov = glassCov;
    }
  }

  // The slab: a band of trim at the edge and the grime under it.
  if (lookKind != 4 && !shop) {
    if (slabBand) {
      float band = mBoxP(ml, -0.05, 0.22, fh, storeyM);
      colour = mix(colour, trimC, band * (1.0 - glassCov) * 0.8);
    }
    colour *= 1.0 - 0.10 * mBoxP(ml, storeyM - 0.12, storeyM + 0.01, fh, storeyM) * (0.5 + weather) * (1.0 - glassCov);
  }

  // Glass: the room's radiance and the coating, in place of the wall.
  float transmit = office ? 0.45 : glassKind == 1 ? 0.6 : 0.8;
  vec3 glassTint = glassKind == 1 ? mix(vec3(1.0), t5.rgb * 1.5, 0.5) : glassKind == 3 ? mix(vec3(1.0), t5.rgb * 1.4, 0.6) : vec3(1.0);
  if (lookKind == 1) transmit = 0.6;
  massEmit = inside * transmit * glassTint * emitCov * massTone;
  colour = mix(colour, vec3(0.0), glassCov);
  vec3 f0 = glassKind == 3 ? mix(vec3(0.04), t5.rgb, 0.3) : glassKind == 2 ? vec3(0.10, 0.11, 0.12) : glassKind == 1 ? mix(vec3(0.05), t5.rgb * 0.12, 0.5) : vec3(0.045);
  massF0 = f0;
  rough = mix(rough, 0.07, glassCov);
  massGlass = glassCov;

  // Dirt washed down the wall in columns: the detail's streaks, as their mean
  // once a column is under a pixel.
  float column = floor(U / 0.8);
  float columnR = fract(sin(column * 12.9898 + t0.a * 78.233 + t3.x) * 43758.5453);
  float runR = fract(sin(column * 4.13 + floor(hM / 9.0) * 7.71 + t3.x * 3.3) * 43758.5453);
  float streak = smoothstep(0.55, 0.95, columnR) * (0.55 + 0.45 * runR);
  streak = mix(streak, 0.13, smoothstep(0.1, 0.6, fw));
  colour *= 1.0 - vec3(0.85, 0.92, 1.0) * (0.16 + 0.30 * weather) * streak * (1.0 - glassCov);
  // A foot that is darker where the street's dirt and the neighbour's shade meet it.
  float foot = 1.0 - smoothstep(0.0, 6.0, hM);
  if (lookKind != 4) colour *= 1.0 - 0.22 * foot * (1.0 - glassCov * 0.5);

  diffuseColor.rgb = mix(diffuseColor.rgb, colour, wallness);
  massRough = mix(0.92, rough, wallness);
  massGlass *= wallness;
  massEmit *= wallness;
}
if (vBld > -0.5 && wallness <= 0.01 && vMassNormal.y > 0.5) {
  // A roof deck: screed, membrane or tile, patched and stained, never one flat grey.
  vec2 rp = vMassWorld.xz / uMetre;
  float rfw = length(fwidth(rp));
  float rn = mNoise(rp * 0.35) - 0.5;
  float rf = mNoise(rp * 1.9) - 0.5;
  float coarse = 1.0 + 0.10 * rn;
  float fineN = 1.0 + 0.06 * rf * (1.0 - smoothstep(0.3, 1.2, rfw));
  float joints = 1.0 - 0.07 * max(mLines(rp.x, 1.2, 0.012, rfw), mLines(rp.y, 3.0, 0.012, rfw));
  diffuseColor.rgb *= coarse * fineN * joints;
}
`,D3=`
#include <roughnessmap_fragment>
roughnessFactor = massRough;
`,k3=`
#include <lights_physical_fragment>
material.specularColor = mix(material.specularColor, massF0, massGlass);
material.specularColorBlended = mix(material.specularColorBlended, massF0, massGlass);
`,U3=`
#include <emissivemap_fragment>
{
  // The room behind the glass, and a sky patch where there is no environment map.
  float facing = clamp(abs(dot(normalize(vViewPosition), normal)), 0.0, 1.0);
  float fresnel = pow(1.0 - facing, 3.0);
  totalEmissiveRadiance += massEmit;
  totalEmissiveRadiance += massGlass * massTone * vec3(0.030, 0.037, 0.048) * (0.4 + 3.0 * fresnel);
}
`,O3=`#define uInteriorLightM ${Ap.toFixed(4)}
`,_h=256;function An(o,l){let r=o*2654435761^l*2246822507;return r^=r>>>16,r=Math.imul(r,2146121005),r^=r>>>15,(r>>>0)/4294967295}const Hp=10246986,P1=[13222838,12169892,13815233,11051928,12563871,10462115,14207920,Hp,15131871],B3=[599e4,7174016,9081755,12106944,5069670],Y1=[7565681,7368816,7697266],H3=[14474973,12962252,11451595,14077885,12567487],W1=[6061470,5205903,9081753,10857648,7244448],L3=[13546914,13546914,13546914,13546914,13546914,12623502,12623502,12623502,12623502,11308676,11308676,11308676,11308676,14140853,14140853,14140853,14140853,10647923,10647923,10647923,14538443,14538443,14538443,12894396,12894396,12894396,12894396,10657433,10657433,10657433,14802907,14802907,9333089,9333089,12618102,12618102,7113109,11320516,11191475],j3=6258591,F3=7239036,X1=14211280,q3=9737364,Z1=9067077,G3=6578782,Q1=9144706,V3=10131343,K3={arterial:5,collector:4,local:3},P3=2,bu=3;function Y3(o,l,r,c,s,f,h,v){let m=1,d=0,x=0;for(let W=0;W<r.length;W+=1){const[J,ye]=r[W],[Me,G]=r[(W+1)%r.length],N=Math.hypot(Me-J,G-ye);N>x&&(x=N,m=(Me-J)/N,d=(G-ye)/N)}const b=r.reduce((W,J)=>W+J[0],0)/r.length,T=r.reduce((W,J)=>W+J[1],0)/r.length;let A=1/0,R=-1/0,L=1/0,S=-1/0;for(const[W,J]of r){const ye=(W-b)*m+(J-T)*d,Me=-(W-b)*d+(J-T)*m;A=Math.min(A,ye),R=Math.max(R,ye),L=Math.min(L,Me),S=Math.max(S,Me)}const j=R-A,P=S-L,k=(W,J)=>[b+m*W-d*J,T+d*W+m*J],_=W=>An(l.id,W);if(f){if(j>24*h){const[W,J]=k((A+R)*.5,(L+S)*.5);o.orientedBox(W,J,m,d,j*.4,.8*h,c,c+.7*h,13159631)}return}if(l.useType==="village"){if(_(71)<.45&&j>6*h){const W=.35+.35*_(72),[J,ye]=k(R-j*W*.5,(L+S)*.5);o.orientedBox(J,ye,m,d,j*W*.5,P*.45,c,c+2.6*h,j3)}if(_(73)<.6){const[W,J]=k(A+1.5*h,L+1.5*h);o.orientedBox(W,J,m,d,.8*h,.8*h,c,c+1.6*h,X1)}return}if(l.heightMetres<9)return;if(l.useType==="commercial"){const W=Lp(r,3.5*h);W&&Q3(W)>60*h*h&&o.parapet(W,c,3.2*h,q3);const J=1+Math.floor(_(77)*2);for(let ye=0;ye<J;ye+=1){const[Me,G]=k(A+j*(.15+.2*ye),S-P*.22);o.orientedBox(Me,G,m,d,2*h,2*h,c,c+3.5*h,X1)}return}const $=(16+4*_(78))*h,Z=Math.max(1,Math.round(j/$)),le=l.floors>=8;for(let W=0;W<Z;W+=1){const J=A+(W+.5)*(j/Z),[ye,Me]=k(J,L+P*.62);o.orientedBox(ye,Me,m,d,(le?3.2:2)*h,(le?3:1.8)*h,c,c+(le?3.6:2.6)*h,s)}if(v??(l.floors<=7&&_(79)<.75)){const W=Math.max(1,Math.floor((P-3*h)/(2.6*h)));for(let J=0;J<W;J+=1){const ye=L+1.6*h+J*2.6*h,[Me,G]=k((A+R)*.5,ye);o.orientedBox(Me,G,m,d,j*(.3+.12*_(80+J)),.7*h,c,c+1.3*h,F3)}}}class I1{positions=[];normals=[];colors=[];tileIds=[];bases=[];seeds=[];blds=[];faces=[];bld=-1;plainBld=-1;base=0;seed=0;tileIndex=new Map;current=-1;colour=new Lt;select(l,r){const c=xu(l,r);let s=this.tileIndex.get(c);s===void 0&&(s=this.tileIndex.size,this.tileIndex.set(c,s)),this.current=s<_h?s:-1}triangles(){return this.positions.length/9}push(l,r,c,s,f,h,v){this.colour.setHex(f),[l,r,c].forEach((m,d)=>{this.positions.push(m[0],m[1],m[2]),this.normals.push(s[0],s[1],s[2]),this.colors.push(this.colour.r*h,this.colour.g*h,this.colour.b*h),this.tileIds.push(this.current),this.bases.push(this.base),this.seeds.push(this.seed),this.blds.push(this.bld),this.faces.push(v?v.u[d]:0,v?v.length:1)})}tri(l,r,c,s,f,h=1,v){const m=r[0]-l[0],d=r[1]-l[1],x=r[2]-l[2],b=c[0]-l[0],T=c[1]-l[1],A=c[2]-l[2],R=d*A-x*T,L=x*b-m*A,S=m*T-d*b;R*s[0]+L*s[1]+S*s[2]>=0?this.push(l,r,c,s,f,h,v):this.push(l,c,r,s,f,h,v&&{u:[v.u[0],v.u[2],v.u[1]],length:v.length})}triSmooth(l,r,c,s,f,h,v,m=1){const d=r[0]-l[0],x=r[1]-l[1],b=r[2]-l[2],T=c[0]-l[0],A=c[1]-l[1],R=c[2]-l[2],L=x*R-b*A,S=b*T-d*R,j=d*A-x*T,P=s[0]+f[0]+h[0],k=s[1]+f[1]+h[1],_=s[2]+f[2]+h[2],$=L*P+S*k+j*_<0,Z=$?[l,c,r]:[l,r,c],le=$?[s,h,f]:[s,f,h];this.colour.setHex(v);for(let W=0;W<3;W+=1)this.positions.push(Z[W][0],Z[W][1],Z[W][2]),this.normals.push(le[W][0],le[W][1],le[W][2]),this.colors.push(this.colour.r*m,this.colour.g*m,this.colour.b*m),this.tileIds.push(this.current),this.bases.push(this.base),this.seeds.push(this.seed),this.blds.push(this.bld),this.faces.push(0,1)}prism(l,r,c,s,f,h=r,v=!0){const m=l.length;if(m<3||!(c>r))return;this.base=h;let d=0,x=0;for(const[T,A]of l)d+=T,x+=A;d/=m,x/=m;for(let T=0;T<m;T+=1){const[A,R]=l[T],[L,S]=l[(T+1)%m],j=L-A,P=S-R,k=Math.hypot(j,P);if(k<1e-9)continue;let _=P/k,$=-j/k;_*((A+L)*.5-d)+$*((R+S)*.5-x)<0&&(_=-_,$=-$);const Z=[_,0,$];this.tri([A,r,R],[L,r,S],[L,c,S],Z,s,1,{u:[0,k,k],length:k}),this.tri([A,r,R],[L,c,S],[A,c,R],Z,s,1,{u:[0,k,0],length:k})}if(!v)return;const b=l.map(([T,A])=>new Zt(T,A));for(const[T,A,R]of y1.triangulateShape(b,[]))this.tri([l[T][0],c,l[T][1]],[l[A][0],c,l[A][1]],[l[R][0],c,l[R][1]],[0,1,0],f,1)}parapet(l,r,c,s){const f=l.length;if(f<3||!(c>0))return;let h=0,v=0;for(const[m,d]of l)h+=m,v+=d;h/=f,v/=f,this.base=r;for(let m=0;m<f;m+=1){const[d,x]=l[m],[b,T]=l[(m+1)%f],A=b-d,R=T-x,L=Math.hypot(A,R);if(L<1e-9)continue;let S=R/L,j=-A/L;S*((d+b)*.5-h)+j*((x+T)*.5-v)<0&&(S=-S,j=-j);for(const P of[1,-1]){const k=[S*P,0,j*P];this.tri([d,r,x],[b,r,T],[b,r+c,T],k,s,1,{u:[0,L,L],length:L}),this.tri([d,r,x],[b,r+c,T],[d,r+c,x],k,s,1,{u:[0,L,0],length:L})}}}pitchedRoof(l,r,c,s,f,h,v){let m=1,d=0,x=0;for(let G=0;G<l.length;G+=1){const[N,se]=l[G],[ne,U]=l[(G+1)%l.length],K=Math.hypot(ne-N,U-se);K>x&&(x=K,m=(ne-N)/K,d=(U-se)/K)}const b=l.reduce((G,N)=>G+N[0],0)/l.length,T=l.reduce((G,N)=>G+N[1],0)/l.length;let A=1/0,R=-1/0,L=1/0,S=-1/0;for(const[G,N]of l){const se=(G-b)*m+(N-T)*d,ne=-(G-b)*d+(N-T)*m;A=Math.min(A,se),R=Math.max(R,se),L=Math.min(L,ne),S=Math.max(S,ne)}const j=(G,N,se)=>[b+m*G-d*N,se,T+d*G+m*N],k=((S-L)*.5+c)*s,_=r,$=r+k,Z=(L+S)*.5,le=A-c,W=R+c,J=f?Math.min(A+(S-L)*.5,(A+R)*.5):le+c,ye=f?Math.max(R-(S-L)*.5,(A+R)*.5):W-c,Me=(G,N)=>{const se=(G[1][1]-G[0][1])*(G[2][2]-G[0][2])-(G[1][2]-G[0][2])*(G[2][1]-G[0][1]),ne=(G[1][2]-G[0][2])*(G[2][0]-G[0][0])-(G[1][0]-G[0][0])*(G[2][2]-G[0][2]),U=(G[1][0]-G[0][0])*(G[2][1]-G[0][1])-(G[1][1]-G[0][1])*(G[2][0]-G[0][0]),K=Math.hypot(se,ne,U)||1,B=ne<0?-1:1,ee=[se/K*B,ne/K*B,U/K*B];this.tri(G[0],G[1],G[2],ee,N),G.length===4&&this.tri(G[0],G[2],G[3],ee,N)};Me([j(le,L-c,_),j(W,L-c,_),j(ye,Z,$),j(J,Z,$)],h),Me([j(le,S+c,_),j(W,S+c,_),j(ye,Z,$),j(J,Z,$)],h),f?(Me([j(le,L-c,_),j(le,S+c,_),j(J,Z,$)],h),Me([j(W,L-c,_),j(W,S+c,_),j(ye,Z,$)],h)):(Me([j(A,L,_),j(A,S,_),j(A,Z,$)],v),Me([j(R,L,_),j(R,S,_),j(R,Z,$)],v))}box(l,r,c,s,f,h){this.orientedBox(l,r,1,0,c,c,s,f,h)}orientedBox(l,r,c,s,f,h,v,m,d){const x=-s,b=c,T=(S,j)=>[l+c*S+x*j,r+s*S+b*j],A=[T(-f,-h),T(f,-h),T(f,h),T(-f,h)],R=this.seed,L=this.bld;this.seed=bu+R%1,this.bld=this.plainBld,this.prism(A,v,m,d,d),this.seed=R,this.bld=L}flat(l,r,c,s){if(l.length<3)return;const f=l.map(([v,m])=>new Zt(v,m)),h=v=>[l[v][0],r(l[v][0],l[v][1])+c,l[v][1]];for(const[v,m,d]of y1.triangulateShape(f,[]))this.tri(h(v),h(m),h(d),[0,1,0],s)}smoothTri(l,r,c,s,f,h){const m=(c[0]-l[0])*(f[2]-l[2])-(c[2]-l[2])*(f[0]-l[0])<0?[[l,r],[c,s],[f,h]]:[[l,r],[f,h],[c,s]];for(const[d,x]of m)this.positions.push(d[0],d[1],d[2]),this.normals.push(0,1,0),this.colors.push(x.r,x.g,x.b),this.tileIds.push(this.current),this.bases.push(0),this.seeds.push(bu),this.blds.push(-1),this.faces.push(0,1)}ribbon(l,r,c){for(let s=0;s+1<l.length;s+=1){const[f,h,v]=l[s],[m,d,x]=l[s+1],b=m-f,T=x-v,A=Math.hypot(b,T);if(A<1e-9)continue;const R=-T/A*r*.5,L=b/A*r*.5,S=[f+R,h,v+L],j=[f-R,h,v-L],P=[m+R,d,x+L],k=[m-R,d,x-L];this.tri(S,j,k,[0,1,0],c),this.tri(S,k,P,[0,1,0],c)}}geometry(){const l=new $t;return l.setAttribute("position",new ct(this.positions,3)),l.setAttribute("normal",new ct(this.normals,3)),l.setAttribute("color",new ct(this.colors,3)),l.setAttribute("aTile",new ct(this.tileIds,1)),l.setAttribute("aBase",new ct(this.bases,1)),l.setAttribute("aSeed",new ct(this.seeds,1)),l.setAttribute("aBld",new ct(this.blds,1)),l.setAttribute("aFace",new ct(this.faces,2)),l.computeBoundingSphere(),l.computeBoundingBox(),l}}function J1(o,l){return o.map((r,c)=>{const s=o[Math.max(0,c-1)],f=o[Math.min(o.length-1,c+1)],h=f[0]-s[0],v=f[2]-s[2],m=Math.hypot(h,v)||1;return[r[0]-v/m*l,r[1],r[2]+h/m*l]})}function $1(o,l,r,c,s,f,h){M3(o,l,r,c,s,f,h,Math.abs(Math.sin(l*12.9898+c*78.233)*43758.5453)%1)}function ou(o){const l=Math.max(o.length,1);return{x_km:o.reduce((r,c)=>r+c.x_km,0)/l,y_km:o.reduce((r,c)=>r+c.y_km,0)/l}}const W3=[{at:-1,colour:5069374},{at:-.9,colour:7306079},{at:-.62,colour:5204064},{at:-.25,colour:3625820},{at:0,colour:3099222},{at:.25,colour:3625820},{at:.62,colour:5204064},{at:.9,colour:7306079},{at:1,colour:5069374}];function X3(o){if(!o)return W3;const l=Math.min(1,Math.max(0,o.moisture)),r=Math.min(1,Math.max(0,.3+1.2*o.sediment+.25*(1-l))),c=(d,x,b)=>new Lt(d).lerp(new Lt(x),b).getHex(),s=c(2902610,4868656,r),f=c(3627100,5920058,r),h=c(5204064,8024136,r),v=c(5069374,10129528,Math.min(1,(1-l)*1.4)),m=c(7306079,11576196,Math.min(1,(1-l)*1.4));return[{at:-1,colour:v},{at:-.9,colour:m},{at:-.62,colour:h},{at:-.25,colour:f},{at:0,colour:s},{at:.25,colour:f},{at:.62,colour:h},{at:.9,colour:m},{at:1,colour:v}]}function ep(o,l,r,c,s,f){const h=X3(f),v=c.metresToScene;let m=l.map(j=>c.toScene(j.x_km,j.y_km));if(m.length<2)return;for(let j=0;j<3&&m.length<600;j+=1){const P=[m[0]];for(let k=0;k+1<m.length;k+=1){const[_,$]=m[k],[Z,le]=m[k+1];P.push([_*.75+Z*.25,$*.75+le*.25],[_*.25+Z*.75,$*.25+le*.75])}P.push(m[m.length-1]),m=P}const d=r*.5*v,x=d+Math.max(2*v,d*.1),b=m.length,T=m.map((j,P)=>{const k=m[Math.max(0,P-1)],_=m[Math.min(b-1,P+1)],$=_[0]-k[0],Z=_[1]-k[1],le=Math.hypot($,Z)||1;return[-Z/le,$/le]}),A=m.map(([j,P],k)=>{let _=c.heightAt(j,P);for(const $ of[-1,1])_=Math.max(_,c.heightAt(j+T[k][0]*d*$,P+T[k][1]*d*$));return _+.22*v}),R=h.map(j=>new Lt(j.colour)),L=new Lt(6253130);let S=0;for(let j=0;j+1<b;j+=1){s(l[Math.min(l.length-1,Math.round(j/(b-1)*(l.length-1)))]),S+=Math.hypot(m[j+1][0]-m[j][0],m[j+1][1]-m[j][1]);const P=.5+.5*Math.sin(S/v*.011+1.3)*Math.sin(S/v*.031),k=(_,$)=>{const Z=h[$].at,le=Z*(Math.abs(Z)===1?x:d),W=R[$].clone();return $>0&&$<h.length-1&&W.lerp(L,P*.28),{p:[m[_][0]+T[_][0]*le,A[_],m[_][1]+T[_][1]*le],colour:W}};for(let _=0;_+1<h.length;_+=1){const $=k(j,_),Z=k(j,_+1),le=k(j+1,_),W=k(j+1,_+1);o.smoothTri($.p,$.colour,Z.p,Z.colour,W.p,W.colour),o.smoothTri($.p,$.colour,W.p,W.colour,le.p,le.colour)}}}const Yc=new Lt;function hh(o){return Yc.setRGB(o[0],o[1],o[2]).getHex()}function Z3(o){return Yc.setHex(o),[Yc.r,Yc.g,Yc.b]}function Q3(o){let l=0;for(let r=0;r<o.length;r+=1){const[c,s]=o[r],[f,h]=o[(r+1)%o.length];l+=c*h-f*s}return Math.abs(l)*.5}function Lp(o,l){const r=o.length;if(r<3||l<=0)return null;let c=0;for(let m=0;m<r;m+=1){const[d,x]=o[m],[b,T]=o[(m+1)%r];c+=d*T-b*x}const s=c>=0?1:-1,f=o.map((m,d)=>{const x=o[(d+1)%r],b=Math.hypot(x[0]-m[0],x[1]-m[1])||1,T=-(x[1]-m[1])/b*s,A=(x[0]-m[0])/b*s;return{px:m[0]+T*l,pz:m[1]+A*l,dx:(x[0]-m[0])/b,dz:(x[1]-m[1])/b}}),h=[];for(let m=0;m<r;m+=1){const d=f[(m+r-1)%r],x=f[m],b=d.dx*x.dz-d.dz*x.dx;if(Math.abs(b)<1e-6){h.push([x.px,x.pz]);continue}const T=((x.px-d.px)*x.dz-(x.pz-d.pz)*x.dx)/b;h.push([d.px+d.dx*T,d.pz+d.dz*T])}let v=0;for(let m=0;m<r;m+=1)v+=h[m][0]*h[(m+1)%r][1]-h[(m+1)%r][0]*h[m][1];return v*s<=0||Math.abs(v)<Math.abs(c)/3?null:h}function I3(o,l){const r=o.heightMetres>=40&&o.useType==="commercial",c=l?H3:o.useType==="village"?L3:r?B3:P1;let s=c[Math.floor(An(o.id,1)*c.length)];s===Hp&&o.heightMetres>25&&(s=P1[0]);const f=Z3(s),h=Bp(f),m=(o.useType==="commercial"||o.useType==="mixedUse")&&o.floors>=2?4.5:0,d=Math.max(o.floors-(m>0?1:0),1);h.shopM=m,h.roofM=Math.max(o.heightMetres,3),h.storeyM=Math.min(Math.max((h.roofM-m)/d,2.7),4.8),h.weather=.2+.4*An(o.id,5),h.baseBand=[f[0]*.7,f[1]*.7,f[2]*.7],h.topBand=f,h.trim=f,h.glassKind=o.useType==="commercial"?2:An(o.id,7)<.4?1:0;const x=An(o.id,8);h.glass=x<.5?[.3,.55,.52]:[.28,.42,.58],h.frame=[.2,.2,.2],h.flags=An(o.id,9)<.35?2:0;const b=o.heightMetres>=24,T=Math.max(...o.footprint.map(A=>Math.hypot(A.x_km-o.footprint[0].x_km,A.y_km-o.footprint[0].y_km)))*1e3<34;if(l)h.kind=Ch;else if(o.facade==="curtainWall")h.kind=T3,h.moduleM=1.2+.6*An(o.id,10),h.unitW=h.moduleM*3,h.glassKind=3,h.glass=[[.42,.66,.66],[.38,.52,.74],[.66,.7,.72],[.3,.33,.36]][Math.floor(An(o.id,11)*4)],h.frame=[.075,.08,.085],h.window=[0,h.unitW,.9,h.storeyM];else if(o.facade==="concreteGlass"||o.facade==="stoneCivic"){h.kind=o.facade==="stoneCivic"?V1:C3,h.unitW=(o.facade==="stoneCivic"?4.9:4.6)*(T?.78:1);const A=h.kind===V1?.9:.3;h.window=[A,h.unitW-A,.8,h.storeyM-.5],h.glassKind=2}else{h.kind=S3,h.unitW=b?3.3:3.6;const A=!!o.balconyBays&&o.balconyBays>0&&o.useType!=="village";h.window=A?[.35,1.55,.9,Math.min(2.4,h.storeyM-.45)]:[h.unitW*.5-.9,h.unitW*.5+.9,.9,Math.min(2.4,h.storeyM-.45)],A&&(h.balcony=[1.75,h.unitW-.35,h.storeyM-.45])}return h}function J3(o,l){const r=l.metresToScene,c=new I1,s=new Map;for(const _ of o.parcels)s.set(_.id,Hs(o.frame,ou(_.ring)));const f=new Float32Array(_h),h=_=>_.map($=>l.toScene($.x_km,$.y_km));for(const _ of o.blocks)c.select(...Hs(o.frame,ou(_.boundary))),c.seed=al.plaza+An(_.boundary.length,9)*.999,c.flat(h(_.boundary),l.heightAt,.15*r,Q1);const v={park:5139254,residential:6716492,villa:6256454,farmstead:7042119,village:8026722,commercial:7302505,mixedUse:7631469,civic:10131084,industrial:9209724},m=(_,$)=>{const Z=$*7919%100/100;switch(_){case"industrial":return Z<.55?{colour:v.industrial,kind:al.yard}:{colour:6447196,kind:al.asphaltLot};case"commercial":case"mixedUse":return Z<.7?{colour:v[_],kind:al.parking}:{colour:v.civic,kind:al.plaza};case"civic":return{colour:v.civic,kind:al.plaza};case"park":case"residential":case"villa":case"farmstead":return{colour:v[_],kind:al.lawn};default:return{colour:v[_]??Q1,kind:bu}}};for(const _ of o.parcels){c.select(...Hs(o.frame,ou(_.ring)));const $=m(_.useType,_.id);c.seed=$.kind+An(_.id,6)*.999,c.flat(h(_.ring),l.heightAt,.25*r,$.colour)}const d=[];for(const _ of o.hdRoads){const $=_.centreline[Math.floor(_.centreline.length/2)];$&&c.select(...Hs(o.frame,$));const Z=_.centreline.map(J=>{const[ye,Me]=l.toScene(J.x_km,J.y_km);return[ye,l.heightAt(ye,Me),Me]});if(Z.length<2)continue;if(_.bridge){const J=Z[0],ye=Z[Z.length-1];Z.forEach((Me,G)=>{Me[1]=J[1]+(ye[1]-J[1])*(G/(Z.length-1))})}for(const J of Z)J[1]+=.35*r;const le=Math.max(_.widthMetres,6),W=_.layer?0:K3[_.class]??0;if(c.ribbon(Z,(le-2*W)*r,G3),W>0)for(const J of[-1,1])c.ribbon(J1(Z,J*(le-W)*.5*r),W*r,V3);W>=2.4&&d.push({pts:Z,offset:(le*.5-W+1.05)*r,tile:$?Hs(o.frame,$):null})}c.seed=bu;for(const _ of o.trees??[]){if(!_.point)continue;c.select(...Hs(o.frame,_.point));const[$,Z]=l.toScene(_.point.x_km,_.point.y_km),le=l.heightAt($,Z),W=w3(_.species),J=F1(W);$1(c,$,le,Z,(_.heightMetres??J.height)*r,Math.max(_.crownRadiusMetres??J.crown,1.5)*r,W)}for(const _ of d){_.tile&&c.select(..._.tile);for(const $ of[-1,1]){const Z=J1(_.pts,$*_.offset);let le=4;for(let W=0;W+1<Z.length;W+=1){const[J,ye,Me]=Z[W],[G,N,se]=Z[W+1],ne=Math.hypot(G-J,se-Me);for(;le<ne;){const U=le/ne,K=J+(G-J)*U,B=Me+(se-Me)*U,ee=b3(o.streetMix,K,B),be=F1(ee);$1(c,K,ye+(N-ye)*U-.35*r,B,be.height*r,be.crown*r,ee),le+=8*r}le-=ne}}}c.seed=0;const x=[],b=(_,$)=>{const Z=Math.max(1,Math.round(($-_.shopM)/Math.max(_.storeyM,2.4)));return x.push({look:_,storeys:Z}),x.length-1};c.plainBld=b(Bp([.5,.5,.5]),3);for(const _ of o.buildings){c.select(...s.get(_.parcelId)??Hs(o.frame,ou(_.footprint)));const $=h(_.footprint);if($.length<3)continue;let Z=1/0;for(const[pe,ve]of $)Z=Math.min(Z,l.heightAt(pe,ve));const le=_.farLook?.startM??0,W=le>0?Z+le*r:Z-1.5*r,J=_.useType==="industrial"&&_.floors<=1,ye=_.farLook??I3(_,J),Me=_.farLook?ye.roofM:Math.max(_.heightMetres,3),G=Me*r,N=hh(ye.wall),se=_.farLook?hh(ye.roof):J?W1[Math.floor(An(_.id,2)*W1.length)]:_.roof==="terracotta"?Z1:Y1[Math.floor(An(_.id,2)*Y1.length)],ne=Z+G;c.seed=An(_.id,61)*.999+(J?P3:0);const U=hh(ye.topN>0||ye.baseN>0?ye.topBand:ye.wall),K=J||Me<9?0:_.useType==="commercial"?_.floors>=12?1.6:1.1:1.2,B=_.floors>=19,ee=_.farLook?ye.crown===2&&!B||ye.crown===4&&!B&&_.floors<=7||ye.crown===3&&!B:!1,be=!_.farLook&&(_.roof==="gable"||_.roof==="hip")&&$.length===4,C=(ee||be)&&$.length===4,Q=_.farLook?se:_.roof==="terracotta"?Z1:8215114,me=ye.podiumFloors>0?(ye.shopM+ye.podiumFloors*ye.podiumStoreyM)*r:0,F=le===0&&me>0&&me<G-6*r?Lp($,ye.setbackM*r):null;if(F)c.bld=b(_3(ye),me/r),c.prism($,W,Z+me,N,se,Z,!0),c.bld=c.plainBld,c.parapet($,Z+me,1.1*r,U),c.bld=b(K1(ye),(G-me)/r),c.prism(F,Z+me,ne,N,se,Z+me,!0);else if(_.tierRing&&_.tierRing.length>=3&&(_.podiumHeightMetres??0)>0&&(_.podiumHeightMetres??0)*r<G){const pe=(_.podiumHeightMetres??0)*r;c.bld=b(ye,_.podiumHeightMetres??0),c.prism($,W,Z+pe,N,se,Z,!0),c.bld=b(K1(ye),Me-(_.podiumHeightMetres??0)),c.prism(h(_.tierRing),Z+pe,ne,N,se,Z+pe,!0)}else if(c.bld=b(ye,Me-le),c.prism($,W,ne,N,se,le>0?W:Z,!C),C){c.bld=c.plainBld;const pe=ee||_.roof==="hip";c.pitchedRoof($,ne,.6*r,ye.crown===3?.7:ee?.5:.62,pe,Q,N)}c.bld=c.plainBld,!C&&K>0&&c.parapet(F??$,ne,K*r,U),C||Y3(c,_,F??$,ne,N,J,r,_.farLook?ye.solar:void 0),c.bld=-1}const T=new I1,A=_=>{const[$,Z]=Hs(o.frame,_),le=xu($,Z);let W=c.tileIndex.get(le);W===void 0&&(W=c.tileIndex.size,c.tileIndex.set(le,W)),T.tileIndex.set(le,W),T.select($,Z)};o.river&&o.river.length>=2&&ep(T,o.river,o.riverWidthMetres??60,l,A,o.riverSetting);for(const _ of o.tributaries??[])_.line.length>=2&&ep(T,_.line,_.widthMetres,l,A,o.riverSetting);let R=null,L=null;if(T.triangles()>0){L=new Xe({vertexColors:!0,roughness:.32,metalness:0,envMapIntensity:.4,polygonOffset:!0,polygonOffsetFactor:-3,polygonOffsetUnits:-3}),L.onBeforeCompile=$=>{$.uniforms.uHidden={value:f},$.vertexShader=$.vertexShader.replace("#include <common>",`#include <common>
attribute float aTile;
varying float vTile;
varying vec3 vWaterWorld;`).replace("#include <worldpos_vertex>",`#include <worldpos_vertex>
vTile = aTile;
vWaterWorld = (modelMatrix * vec4(transformed, 1.0)).xyz;`),$.fragmentShader=$.fragmentShader.replace("#include <common>",`#include <common>
uniform float uHidden[256];
varying float vTile;
varying vec3 vWaterWorld;`).replace("#include <color_fragment>",`if (vTile >= 0.0 && uHidden[int(vTile + 0.5)] > 0.5) discard;
#include <color_fragment>`).replace("#include <emissivemap_fragment>",`#include <emissivemap_fragment>
          {
            // Sky on the surface: a little face-on, most of it at a grazing angle.
            float facing = clamp(abs(dot(normalize(vViewPosition), normal)), 0.0, 1.0);
            float fresnel = pow(1.0 - facing, 3.0);
            vec3 sky = vec3(0.30, 0.44, 0.60);
            // A broad, slow, non-repeating swell moves the reflection about; it is
            // value noise on world position, averaged out once a pixel spans it, so
            // from the air the river is a smooth sky reflection.
            vec2 wp = vWaterWorld.xz / 0.0016;
            vec2 wi = floor(wp); vec2 wf = fract(wp); wf = wf * wf * (3.0 - 2.0 * wf);
            float h00 = fract(sin(dot(wi, vec2(127.1, 311.7))) * 43758.5453);
            float h10 = fract(sin(dot(wi + vec2(1.0, 0.0), vec2(127.1, 311.7))) * 43758.5453);
            float h01 = fract(sin(dot(wi + vec2(0.0, 1.0), vec2(127.1, 311.7))) * 43758.5453);
            float h11 = fract(sin(dot(wi + vec2(1.0, 1.0), vec2(127.1, 311.7))) * 43758.5453);
            float swell = mix(mix(h00, h10, wf.x), mix(h01, h11, wf.x), wf.y);
            float pix = max(length(dFdx(wp)), length(dFdy(wp)));
            float ripple = mix(swell, 0.5, smoothstep(0.35, 1.2, pix));
            totalEmissiveRadiance += sky * (0.02 + 0.55 * fresnel) * (0.88 + 0.24 * ripple);
          }`)};const _=T.geometry();R=new mt(_,L),R.name="cityWater",R.receiveShadow=!1,R.castShadow=!1,R.renderOrder=3}const S=c.geometry(),j=z3(x),P=new Xe({vertexColors:!0,roughness:.92,metalness:0,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2});P.onBeforeCompile=_=>{_.uniforms.uMetre={value:r},_.uniforms.uHidden={value:f},_.uniforms.uMassLook={value:j},_.vertexShader=_.vertexShader.replace("#include <common>",`#include <common>
attribute float aTile;
attribute float aBase;
attribute float aSeed;
varying float vTile;
varying float vBase;
varying float vSeed;
varying vec3 vMassWorld;
varying vec3 vMassNormal;
`+A3).replace("#include <worldpos_vertex>",`#include <worldpos_vertex>
vTile = aTile;
vBase = aBase;
vSeed = aSeed;
vMassWorld = (modelMatrix * vec4(transformed, 1.0)).xyz;
vMassNormal = normalize(mat3(modelMatrix) * objectNormal);
`+E3),_.fragmentShader=_.fragmentShader.replace("#include <common>",`#include <common>
`+O3+`uniform float uMetre;
uniform float uHidden[256];
varying float vTile;
varying float vBase;
varying float vSeed;
varying vec3 vMassWorld;
varying vec3 vMassNormal;
`+Cp+R3).replace("#include <color_fragment>",`if (vTile >= 0.0 && uHidden[int(vTile + 0.5)] > 0.5) discard;
        ${N3}
        // Open ground of a parcel: joints, bays, containers, stains by use.
        if (seedKind > 3.5 && vMassNormal.y > 0.9) {
          vec2 gp = vMassWorld.xz / uMetre;
          diffuseColor.rgb = groundSurface(seedKind, diffuseColor.rgb, gp, length(fwidth(gp)), fract(vSeed));
        }
        `).replace("#include <roughnessmap_fragment>",D3).replace("#include <lights_physical_fragment>",k3).replace("#include <emissivemap_fragment>",U3)},P.customProgramCacheKey=()=>"city-mass-look";const k=new mt(S,P);return k.name="cityMass",k.castShadow=!0,k.receiveShadow=!0,{mesh:k,water:R,triangles:c.triangles()+T.triangles(),setTileHidden(_,$,Z){const le=c.tileIndex.get(xu(_,$));le!==void 0&&le<_h&&(f[le]=Z?1:0)},dispose(){S.dispose(),P.dispose(),j.dispose(),R?.geometry.dispose(),L?.dispose()}}}const tp=1.7,$3=4.5,ex=4,tx=9e3,ax=.9,nx=new Set(["KeyW","KeyA","KeyS","KeyD","KeyQ","KeyE","Space","ArrowUp","ArrowDown","ArrowLeft","ArrowRight","ShiftLeft","ShiftRight","ControlLeft","ControlRight"]);class ox{constructor(l){this.host=l;const r=(m,d)=>{window.addEventListener(m,d),this.cleanup.push(()=>window.removeEventListener(m,d))};r("keydown",m=>{!this.active||this.typing(m)||nx.has(m.code)&&(this.keys.add(m.code),m.preventDefault())}),r("keyup",m=>{this.keys.delete(m.code)}),r("blur",()=>this.keys.clear());const c=l.dom,s=m=>{this.active&&(this.dragging=!0,this.pointer=m.pointerId,c.setPointerCapture?.(m.pointerId))},f=m=>{!this.active||!this.dragging||m.pointerId!==this.pointer||(this.yaw-=m.movementX*.0026,this.pitch=Ve.clamp(this.pitch-m.movementY*.0026,-1.5,1.5))},h=m=>{m.pointerId===this.pointer&&(this.dragging=!1,this.pointer=-1,c.releasePointerCapture?.(m.pointerId))},v=m=>{this.active&&(m.preventDefault(),this.speedScale=Ve.clamp(this.speedScale*Math.exp(-m.deltaY*.0015),.05,20))};c.addEventListener("pointerdown",s),c.addEventListener("pointermove",f),c.addEventListener("pointerup",h),c.addEventListener("pointercancel",h),c.addEventListener("wheel",v,{passive:!1}),this.cleanup.push(()=>{c.removeEventListener("pointerdown",s),c.removeEventListener("pointermove",f),c.removeEventListener("pointerup",h),c.removeEventListener("pointercancel",h),c.removeEventListener("wheel",v)})}active=!1;walking=!1;groundTarget=new ot;speedMs=0;onChange=null;yaw=0;pitch=0;speedScale=1;keys=new Set;dragging=!1;pointer=-1;forward=new ot;right=new ot;euler=new Nh(0,0,0,"YXZ");cleanup=[];typing(l){const r=l.target;return!!(r&&/^(INPUT|SELECT|TEXTAREA)$/.test(r.tagName))}enter(l=!1){const r=this.host.camera;r.up.set(0,1,0),r.getWorldDirection(this.forward),this.yaw=Math.atan2(-this.forward.x,-this.forward.z),this.pitch=Math.asin(Ve.clamp(this.forward.y,-1,1)),this.active=!0,this.walking=l,this.keys.clear(),l&&this.snapToEye(),this.onChange?.()}exit(){this.active&&(this.active=!1,this.dragging=!1,this.keys.clear(),this.onChange?.())}setWalking(l){this.walking!==l&&(this.walking=l,l&&(this.pitch=Math.max(this.pitch,-.35),this.snapToEye()),this.onChange?.())}snapToEye(){const{camera:l,metresToScene:r}=this.host;l.position.y=this.host.groundHeight(l.position.x,l.position.z)+tp*r}update(l){if(!this.active)return;const{camera:r,metresToScene:c,halfExtent:s}=this.host,f=Math.min(l,.1);this.euler.set(this.pitch,this.yaw,0),r.quaternion.setFromEuler(this.euler);const h=this.host.groundHeight(r.position.x,r.position.z),v=Math.max(0,(r.position.y-h)/c),m=this.keys.has("ShiftLeft")||this.keys.has("ShiftRight")?4:1,d=this.walking?$3:Ve.clamp(v*ax,ex,tx);this.speedMs=d*m*this.speedScale;const x=this.speedMs*c*f,b=this.keys,T=(b.has("KeyW")||b.has("ArrowUp")?1:0)-(b.has("KeyS")||b.has("ArrowDown")?1:0),A=(b.has("KeyD")||b.has("ArrowRight")?1:0)-(b.has("KeyA")||b.has("ArrowLeft")?1:0),R=(b.has("Space")||b.has("KeyE")?1:0)-(b.has("KeyQ")||b.has("ControlLeft")||b.has("ControlRight")?1:0);this.walking?this.forward.set(-Math.sin(this.yaw),0,-Math.cos(this.yaw)):r.getWorldDirection(this.forward),this.right.set(-this.forward.z,0,this.forward.x),this.right.lengthSq()>1e-9&&this.right.normalize(),r.position.addScaledVector(this.forward,T*x),r.position.addScaledVector(this.right,A*x),this.walking||(r.position.y+=R*x);const L=s*.998;r.position.x=Ve.clamp(r.position.x,-L,L),r.position.z=Ve.clamp(r.position.z,-L,L);const S=this.host.groundHeight(r.position.x,r.position.z),j=tp*c;if(this.walking){const P=S+j;r.position.y+=(P-r.position.y)*Math.min(1,f*14)}else r.position.y<S+j&&(r.position.y=S+j);r.updateMatrixWorld(),this.updateGroundTarget(S,v)}updateGroundTarget(l,r){const{camera:c,metresToScene:s}=this.host;c.getWorldDirection(this.forward);const h=Math.max(30,r*14)*s;let v=h;if(this.forward.y<-1e-4){let m=0,d=Math.max(2*s,h/64),x=0;for(let b=0;b<96&&m<h;b+=1){m+=d;const T=c.position.x+this.forward.x*m,A=c.position.z+this.forward.z*m;if(c.position.y+this.forward.y*m<=this.host.groundHeight(T,A)){let L=x,S=m;for(let j=0;j<6;j+=1){const P=(L+S)*.5,k=c.position.x+this.forward.x*P,_=c.position.z+this.forward.z*P;c.position.y+this.forward.y*P<=this.host.groundHeight(k,_)?S=P:L=P}v=Math.min(h,S);break}x=m,d*=1.08}}this.groundTarget.copy(c.position).addScaledVector(this.forward,Math.max(v,1.2*s))}dispose(){for(const l of this.cleanup)l();this.cleanup.length=0}}new ot(-.58,.55,-.6).normalize();const lx=new Lt().setRGB(.2,.195,.185,xg);function sx(o,l){const r=new dp(o),c=new fp,s=new mt(new js(100,32,20),l);s.frustumCulled=!1,c.add(s);const f=new mt(new js(90,32,10,0,Math.PI*2,Math.PI*.515,Math.PI*.485),new zn({color:lx,side:hp,fog:!1}));f.renderOrder=1,f.frustumCulled=!1,c.add(f);const h=r.fromScene(c,.04).texture;return s.geometry.dispose(),f.geometry.dispose(),f.material.dispose(),r.dispose(),h}const Va=1.6,Il=[];for(let o=0;o<=44;o+=1)Il.push(1+.9*Math.pow(o/44,1.6));Il.push(2.1,2.4,2.9,3.6,4.8,7,11,19);function Ni(o,l,r=1,c=2){if(l<c*4||o.length<l*l*r)return o;const s=f=>Math.min(l-1-c,Math.max(c,f));for(let f=0;f<l;f+=1){const h=f>=c&&f<l-c;for(let v=0;v<l;v+=1){if(h&&v>=c&&v<l-c){v=l-c-1;continue}const m=(s(f)*l+s(v))*r,d=(f*l+v)*r;for(let x=0;x<r;x+=1)o[d+x]=o[m+x]}}return o}function ix(o){const{heights:l,meshSize:r,minElevation:c,metresToScene:s,map:f,waterHeights:h,waterMask:v,waterMaskSize:m}=o,d=r-1,x=(B,ee)=>Math.max(0,l[ee*r+B]-c)*s,b=(B,ee)=>{const be=Ve.clamp((B+Va)/(2*Va)*d,0,d),C=Ve.clamp((ee+Va)/(2*Va)*d,0,d),Q=Math.floor(be),me=Math.floor(C),F=Math.min(d,Q+1),pe=Math.min(d,me+1),ve=be-Q,Ee=C-me;return Ve.lerp(Ve.lerp(x(Q,me),x(F,me),ve),Ve.lerp(x(Q,pe),x(F,pe),ve),Ee)},T=B=>B<-Va?-2*Va-B:B>Va?2*Va-B:B,A=[],R=[],L=B=>-Va+2*Va*B/d,S=(B,ee)=>{A.push([L(B),L(ee),x(B,ee)]),R.push([B,ee])};for(let B=0;B<d;B+=1)S(B,0);for(let B=0;B<d;B+=1)S(d,B);for(let B=d;B>0;B-=1)S(B,d);for(let B=d;B>0;B-=1)S(0,B);const j=A.length,P=new Float32Array(j),k=[];for(let B=0;B<j;B+=1){const[ee,be]=R[B],C=Math.round(ee/d*(m-1)),Q=Math.round(be/d*(m-1));v[Q*m+C]>96&&(P[B]=1,k.push(Math.max(0,h[be*r+ee]-c)*s))}k.sort((B,ee)=>B-ee);const _=k.length?k[Math.floor(k.length/2)]:0,$=B=>{const ee=new Float32Array(j*3+1);for(let C=0;C<j*3;C+=1)ee[C+1]=ee[C]+P[C%j];const be=new Float32Array(j);for(let C=0;C<j;C+=1)be[C]=(ee[j+C+B+1]-ee[j+C-B])/(2*B+1);return be},Z=$(Math.max(2,Math.round(r/60))),le=$(Math.max(4,Math.round(r/5))),W=A.filter((B,ee)=>P[ee]===0).map(B=>B[2]).sort((B,ee)=>B-ee),J=W.length?W[Math.floor(W.length*.2)]:_,ye=new Float32Array(j*Il.length*3),Me=new Float32Array(j*Il.length*2),G=new Float32Array(j*Il.length*2);for(let B=0;B<Il.length;B+=1){const ee=Il[B];for(let be=0;be<j;be+=1){const[C,Q,me]=A[be],F=C*ee,pe=Q*ee;let ve=me;if(B>0){const ue=(ee-1)*.5,Ke=1-Ve.smoothstep(ue,0,.42);ve=J+(b(T(F),T(pe))-J)*Ke*Ke,ve=Ve.lerp(ve,_,Math.max(Z[be],Ve.smoothstep(le[be],.05,.3)))}G[(B*j+be)*2]=Z[be],G[(B*j+be)*2+1]=le[be];const Ee=(B*j+be)*3;ye[Ee]=F,ye[Ee+1]=ve,ye[Ee+2]=pe;const ke=(B*j+be)*2;Me[ke]=(F+Va)/(2*Va),Me[ke+1]=1-(pe+Va)/(2*Va)}}const N=new Uint32Array(j*(Il.length-1)*6);let se=0;for(let B=0;B<Il.length-1;B+=1)for(let ee=0;ee<j;ee+=1){const be=B*j+ee,C=B*j+(ee+1)%j,Q=be+j,me=C+j;N[se++]=be,N[se++]=C,N[se++]=Q,N[se++]=C,N[se++]=me,N[se++]=Q}const ne=new $t;ne.setAttribute("position",new Qt(ye,3)),ne.setAttribute("uv",new Qt(Me,2)),ne.setAttribute("aSea",new Qt(G,2)),ne.setIndex(new Qt(N,1)),ne.computeVertexNormals(),f.wrapS=f.wrapT=wg,f.needsUpdate=!0;const U=new Xe({map:f,roughness:1,metalness:0});U.onBeforeCompile=B=>{B.vertexShader=B.vertexShader.replace("#include <common>",`#include <common>
attribute vec2 aSea;
varying vec2 vLandP;
varying vec3 vLandW;
varying vec2 vSea;`).replace("#include <begin_vertex>",`#include <begin_vertex>
vLandP = position.xz;
vLandW = position;
vSea = aSea;`),B.fragmentShader=B.fragmentShader.replace("#include <common>",`#include <common>
varying vec2 vLandP;
varying vec3 vLandW;
varying vec2 vSea;
float gSeaMask = 0.0;
float landHash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float landNoise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(landHash(i), landHash(i + vec2(1.0, 0.0)), f.x), mix(landHash(i + vec2(0.0, 1.0)), landHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float landFbm(vec2 p) {
  float v = 0.0, a = 0.5;
  mat2 r = mat2(0.80, -0.60, 0.60, 0.80);
  for (int i = 0; i < 5; i++) { v += a * landNoise(p); p = r * p * 2.03 + 11.7; a *= 0.5; }
  return v;
}`).replace("#include <map_fragment>",`
{
  vec2 t = (vLandP + ${Va.toFixed(1)}) / ${(2*Va).toFixed(1)};
  vec2 beyond = max(max(-t, t - 1.0), 0.0);
  float outside = length(beyond); // tile widths past the edge
  // Close to the edge: the tile's own image, losing detail with distance (the
  // mirror must not read as a reflection). Far: its regional average.
  // Mirrored by hand and held off the image's own border (the generator's outlet
  // row and the wet margin shaded around it). Only its broad tones are used: the
  // terrain repaints its fields and natural ground itself, so the image's detail
  // would not match what the tile shows.
  vec2 mirrored = 0.03 + 0.94 * (1.0 - abs(1.0 - mod(vMapUv, 2.0)));
  vec3 nearColour = texture2D(map, mirrored, 4.5 + 3.5 * smoothstep(0.0, 0.10, outside)).rgb;
  vec3 region = mix(texture2D(map, mirrored, 8.0).rgb, texture2D(map, vec2(0.5), 12.0).rgb, 0.55);
  float broad = landFbm(vLandP * 1.9) * 0.7 + landFbm(vLandP * 7.3 + 4.0) * 0.3;
  region *= 0.72 + 0.56 * broad;
  vec3 land = mix(nearColour, region, smoothstep(0.04, 0.30, outside));
  // The terrain builds its natural ground darker and greyer than the baked image
  // (rock, soil and grass at their measured reflectance); match it.
  land = mix(land, vec3(dot(land, vec3(0.3, 0.55, 0.15))), 0.30) * 0.62;
  // The shoreline between a wet and a dry stretch of the edge wanders instead of
  // leaving the tile along a ruled line.
  float shore = (landFbm(vLandP * 1.7 + 7.0) - 0.5) * 1.5 * smoothstep(0.0, 0.25, vSea.y) * smoothstep(1.0, 0.75, vSea.y);
  gSeaMask = smoothstep(0.47, 0.53, mix(vSea.x, vSea.y + shore, smoothstep(0.0, 0.08, outside)));
  diffuseColor.rgb *= land * (1.0 - gSeaMask);
}`).replace("#include <emissivemap_fragment>",`#include <emissivemap_fragment>
#if defined( USE_FOG ) && ! defined( FOG_EXP2 )
if (gSeaMask > 0.0) {
  // Open sea, the same water as the tile's (Terrain3D's water shader): a dark
  // body under the mirrored sky, and the sun's glitter path.
  vec3 seaView = normalize(cameraPosition - vLandW);
  float seaFacing = max(seaView.y, 0.0);
  float seaFresnel = 0.02 + 0.98 * pow(1.0 - seaFacing, 5.0);
  vec3 seaMirror = vec3(-seaView.x, abs(seaView.y) + 0.02, -seaView.z);
  vec3 seaSky = atmSky(normalize(seaMirror), max(cameraPosition.y * fogNear, 2.0), fogFar);
  float seaSun = max(dot(reflect(-ATM_SUN, vec3(0.0, 1.0, 0.0)), seaView), 0.0);
  float seaGlitter = pow(seaSun, 90.0) * 0.35 + pow(seaSun, 900.0) * 6.0;
  vec3 sea = vec3(0.009, 0.056, 0.077) * (1.0 - seaFresnel) + seaSky * seaFresnel * 0.75
    + atmSunTransmittance(fogFar) * seaGlitter * (0.3 + 0.7 * seaFresnel);
  totalEmissiveRadiance += sea * gSeaMask;
}
#endif`)};const K=new mt(ne,U);return K.name="horizon-land",K.frustumCulled=!1,K.matrixAutoUpdate=!1,K.userData.noOcclusion=!0,K}function Hh(o){return 4e-6*Math.pow(30,Ve.clamp(o,0,10)/10)}const dh=o=>Number.isInteger(o)?`${o}.0`:`${o}`;function jp(o){return`
const vec3 ATM_SUN = vec3(${dh(o.x)}, ${dh(o.y)}, ${dh(o.z)});
// Rayleigh scattering of air at sea level (1/m) for 680, 550, 440 nm, and the
// scale heights of air and of the haze layer.
const vec3 ATM_BR = vec3(5.8e-6, 13.5e-6, 33.1e-6);
const float ATM_HR = 8000.0;
const float ATM_HM = 1300.0;
// Sun irradiance in scene radiance units, set so a clear horizon sits where a
// photograph exposed for the land puts it.
const float ATM_E = 5.8;

// Relative optical air mass (Kasten and Young): 1 overhead, about 38 at the horizon.
float atmAirmass(float y) {
  float z = degrees(acos(clamp(y, 0.0, 1.0)));
  return 1.0 / (max(y, 0.0) + 0.50572 * pow(96.07995 - z, -1.6364));
}
// Colour of direct sunlight after the air above the ground.
vec3 atmSunTransmittance(float betaM) {
  return exp(-(ATM_BR * ATM_HR + vec3(betaM * ATM_HM)) * atmAirmass(ATM_SUN.y));
}
// What a long lit path converges to in direction d (unit): the horizon's colour.
vec3 atmSource(vec3 d, float betaM) {
  float c = dot(d, ATM_SUN);
  float pR = 0.0597 * (1.0 + c * c);
  // Two lobes: a tight one for the glare around the sun, a broad one for the
  // whitening of the whole sunward half of the sky.
  float g1 = 0.80, g2 = 0.35;
  float pM = 0.0796 * (0.55 * (1.0 - g1 * g1) / pow(1.0 + g1 * g1 - 2.0 * g1 * c, 1.5)
                     + 0.45 * (1.0 - g2 * g2) / pow(1.0 + g2 * g2 - 2.0 * g2 * c, 1.5));
  vec3 tR = ATM_BR * ATM_HR;
  vec3 tM = vec3(betaM * ATM_HM);
  // The sun reaches the scattering air already reddened; multiple scattering puts
  // most of the blue back, so only part of that tint is applied.
  // Strongly toward the sun (the glow of a low sun is the colour of the sun),
  // hardly at all across the sky from it.
  vec3 sun = pow(atmSunTransmittance(betaM), vec3(0.10 + 0.55 * pow(max(c, 0.0), 1.5)));
  vec3 single = (tR * pR + tM * pM) / (tR + tM);
  // Light scattered more than once: isotropic, the colour of the open sky.
  // Generous: it is most of what makes a clear sky luminous overhead instead of navy.
  vec3 multiple = vec3(0.011, 0.028, 0.052) * (0.6 + 0.4 * ATM_SUN.y);
  return ATM_E * sun * (single + multiple);
}
// Optical depth (Rayleigh rgb, Mie a) of the segment from height h0 (m) along a
// ray climbing dy per metre for dist metres, in an exponential atmosphere.
vec4 atmSegment(float h0, float dy, float dist, float betaM) {
  float h1 = max(h0 + dy * dist, 0.0);
  float sR, sM;
  if (abs(dy) < 1.0e-3) {
    sR = exp(-h0 / ATM_HR) * dist;
    sM = exp(-h0 / ATM_HM) * dist;
  } else {
    sR = ATM_HR * (exp(-h0 / ATM_HR) - exp(-h1 / ATM_HR)) / dy;
    sM = ATM_HM * (exp(-h0 / ATM_HM) - exp(-h1 / ATM_HM)) / dy;
  }
  return vec4(ATM_BR * sR, betaM * sM);
}
// Sky radiance in direction d seen from height h0 (m).
vec3 atmSky(vec3 d, float h0, float betaM) {
  float m = atmAirmass(d.y);
  vec3 up = (ATM_BR * ATM_HR * exp(-h0 / ATM_HR) + vec3(betaM * ATM_HM * exp(-h0 / ATM_HM))) * m;
  // Below the horizon the ray ends on the ground: all the air beneath the eye.
  float slope = max(-d.y, 1.0e-4);
  vec3 down = (ATM_BR * ATM_HR * (1.0 - exp(-h0 / ATM_HR)) + vec3(betaM * ATM_HM * (1.0 - exp(-h0 / ATM_HM)))) / slope
    + (ATM_BR * ATM_HR + vec3(betaM * ATM_HM)) * 38.0 * exp(-h0 / 2500.0);
  // Blend what is seen, not the depths: the depth below the horizon is all but
  // infinite and would hold the blend at "saturated" until its last pixel.
  vec3 filled = mix(1.0 - exp(-down), 1.0 - exp(-up), smoothstep(-0.02, 0.035, d.y));
  return atmSource(d, betaM) * filled;
}
// Surface radiance after the air between it and the eye. rayDir is unit, from the
// eye; dist in metres; h0 the eye's height in metres.
vec3 atmAerial(vec3 colour, vec3 rayDir, float dist, float h0, float betaM, out vec3 airlight, out vec3 transmittance) {
  vec4 seg = atmSegment(max(h0, 0.0), rayDir.y, dist, betaM);
  transmittance = exp(-(seg.rgb + vec3(seg.a)));
  airlight = atmSource(rayDir, betaM);
  // Looking down from high up, the whole Rayleigh column lies over the land as a
  // blue veil. Every high-altitude camera filters most of it out; so does this
  // one, increasingly with height. Level views are untouched, so the far ground
  // still meets the sky at the sky's own colour.
  airlight *= mix(1.0, 0.45, smoothstep(1500.0, 14000.0, h0) * smoothstep(0.0, -0.2, rayDir.y));
  return colour * transmittance + airlight * (1.0 - transmittance);
}
`}let ap=null;function rx(o){const l=o.toArray().join(",");if(ap===l)return;ap=l;const r=vu;r.fog_pars_vertex=`
#ifdef USE_FOG
  varying float vFogDepth;
  varying vec3 vFogView;
#endif
`,r.fog_vertex=`
#ifdef USE_FOG
  vFogDepth = - mvPosition.z;
  vFogView = mvPosition.xyz;
#endif
`,r.fog_pars_fragment=`
#ifdef USE_FOG
  uniform vec3 fogColor;
  varying float vFogDepth;
  varying vec3 vFogView;
  #ifdef FOG_EXP2
    uniform float fogDensity;
  #else
    // near: metres per scene unit. far: haze (Mie) coefficient per metre.
    uniform float fogNear;
    uniform float fogFar;
    ${jp(o)}
  #endif
#endif
`,r.fog_fragment=`
#ifdef USE_FOG
  #ifdef FOG_EXP2
    float fogFactor = 1.0 - exp( - fogDensity * fogDensity * vFogDepth * vFogDepth );
    gl_FragColor.rgb = mix( gl_FragColor.rgb, fogColor, fogFactor );
  #else
    // The orthographic satellite view looks straight down through the whole
    // column from nowhere in particular: its haze belongs to the image, not here.
    if ( ! isOrthographic ) {
      vec3 fogRay = normalize( ( vec4( vFogView, 0.0 ) * viewMatrix ).xyz );
      vec3 fogAir, fogT;
      atmAerial( vec3( 0.0 ), fogRay, length( vFogView ) * fogNear, cameraPosition.y * fogNear, fogFar, fogAir, fogT );
      // Drawn straight to the screen, the surface is already tone mapped and
      // encoded at this point, so the air has to be too.
      #ifdef TONE_MAPPING
        fogAir = toneMapping( fogAir );
      #endif
      fogAir = linearToOutputTexel( vec4( fogAir, 1.0 ) ).rgb;
      gl_FragColor.rgb = gl_FragColor.rgb * fogT + fogAir * ( 1.0 - fogT );
    }
  #endif
#endif
`}function cx(o,l){return new bg(16777215,o,Hh(l))}const ux=`
  varying vec3 vDir;
  void main() {
    vDir = position;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,fx=o=>`
  varying vec3 vDir;
  uniform float uTime;
  uniform float uBetaM;
  uniform float uCameraHeight;
  uniform float uCoverage;
  uniform float uAmbientBake;
  ${jp(o)}

  float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
  float vnoise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
  }
  float fbm(vec2 p) {
    float v = 0.0, a = 0.5;
    mat2 r = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 6; i++) { v += a * vnoise(p); p = r * p * 2.07 + vec2(19.7, 7.3); a *= 0.5; }
    return v;
  }
  // Cloud density over the layer's plane (unit: about 1.5 km).
  float cloudField(vec2 uv, vec2 drift) {
    float warp = fbm(uv * 0.18 + drift);
    float broad = fbm(uv * 0.30 + (warp - 0.5) * 2.2 + drift * 1.7);
    float detail = fbm(uv * 1.9 + warp * 3.0 - drift * 2.3);
    return broad * 0.80 + detail * 0.20;
  }

  void main() {
    vec3 d = normalize(vDir);
    float y = d.y;
    vec3 col = atmSky(d, uCameraHeight, uBetaM);

    // The disc: bright enough to bloom, coloured by the air it came through.
    float s = max(dot(d, ATM_SUN), 0.0);
    vec3 sunColour = atmSunTransmittance(uBetaM);
    col += sunColour * (smoothstep(0.99989, 0.99996, s) * 90.0 + pow(s, 1800.0) * 3.0) * step(0.0, y);

    // Cumulus on a plane overhead, seen from below. From the stratosphere the
    // layer is underneath, where the terrain view draws its own.
    float below = 1.0 - smoothstep(2500.0, 7000.0, uCameraHeight);
    if (y > 0.004 && below > 0.0) {
      vec2 uv = d.xz / (y + 0.10) * 3.2;
      vec2 drift = vec2(uTime * 0.0022, uTime * 0.0009);
      float f = cloudField(uv, drift);
      float edge = mix(0.72, 0.40, uCoverage);
      float cover = smoothstep(edge, edge + 0.20, f);
      if (cover > 0.001) {
        // Light through the cloud: sample the field a step toward the sun; a
        // thick neighbour there puts this spot in shade (grey base, lit rim).
        vec2 toSun = normalize(ATM_SUN.xz - d.xz * (ATM_SUN.y / max(y, 0.05)) + 1.0e-4);
        float toward = cloudField(uv + toSun * 0.55, drift);
        float thickness = smoothstep(edge, edge + 0.34, f);
        float shade = clamp(1.0 - 1.15 * smoothstep(edge - 0.05, edge + 0.30, toward) * thickness, 0.0, 1.0);
        vec3 ambient = atmSky(vec3(0.0, 1.0, 0.0), uCameraHeight, uBetaM) * 1.35 + atmSource(vec3(d.x, 0.0, d.z), uBetaM) * 0.30;
        vec3 lit = sunColour * (0.95 + 1.6 * pow(s, 8.0) * (1.0 - thickness));
        vec3 cloud = ambient * (0.55 + 0.45 * (1.0 - thickness)) + lit * (0.16 + 0.84 * shade);
        // The layer is 2 km up: toward the horizon it is tens of kilometres of
        // air away and goes the way of everything else that far.
        float dist = 2000.0 / (y + 0.02);
        vec3 airlight, trans;
        cloud = atmAerial(cloud, d, dist, uCameraHeight, uBetaM, airlight, trans);
        col = mix(col, cloud, cover * 0.96 * below * smoothstep(0.004, 0.05, y));
      }
    }

    // Baked as the scene's ambient light, the sky stands for all the light that
    // is not the sun: itself, but also what the ground and every sunlit surface
    // send back up, which is not blue. A single-scattering sky alone lit every
    // shadow a saturated blue.
    col = mix(col, vec3(dot(col, vec3(0.2126, 0.7152, 0.0722))) * 0.78, 0.5 * uAmbientBake);
    col *= mix(1.0, 0.70, uAmbientBake);
    gl_FragColor = vec4(col, 1.0);
    #include <tonemapping_fragment>
    #include <colorspace_fragment>
  }
`;function hx(o,l,r){const c={uTime:{value:0},uBetaM:{value:Hh(l)},uCameraHeight:{value:2},uCoverage:{value:r},uAmbientBake:{value:0}};return{material:new Ra({vertexShader:ux,fragmentShader:fx(o),uniforms:c,side:hp,depthWrite:!1,depthTest:!1,fog:!1}),uniforms:c}}function dx(){const o=new Bh({name:"LensShader",uniforms:{tDiffuse:{value:null},uTime:{value:0}},vertexShader:`
      varying vec2 vUv;
      void main() {
        vUv = uv;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }`,fragmentShader:`
      uniform sampler2D tDiffuse;
      uniform float uTime;
      varying vec2 vUv;
      float grainHash(vec2 p) {
        vec3 q = fract(vec3(p.xyx) * 0.1031);
        q += dot(q, q.yzx + 33.33);
        return fract((q.x + q.y) * q.z);
      }
      void main() {
        vec2 fromCentre = vUv - 0.5;
        float r2 = dot(fromCentre, fromCentre);
        // Lateral chromatic aberration: red and blue magnified a hair differently.
        vec2 spread = fromCentre * r2 * 0.0045;
        vec3 colour = vec3(
          texture2D(tDiffuse, vUv + spread).r,
          texture2D(tDiffuse, vUv).g,
          texture2D(tDiffuse, vUv - spread).b
        );
        // The print: a film's shoulder and toe on top of the tone curve (deeper
        // shadows, highlights that keep rolling), and a little more colour.
        colour = clamp(colour, 0.0, 1.0);
        vec3 curved = colour * colour * (3.0 - 2.0 * colour);
        colour = mix(colour, curved, 0.26);
        float grey = dot(colour, vec3(0.2126, 0.7152, 0.0722));
        colour = mix(vec3(grey), colour, 1.10);
        // Natural vignetting, under half a stop at the corners.
        colour *= mix(1.0, 0.74, smoothstep(0.08, 0.62, r2));
        // Grain, re-drawn each frame; least in the highlights.
        float luma = dot(colour, vec3(0.2126, 0.7152, 0.0722));
        float grain = grainHash(gl_FragCoord.xy + fract(uTime) * 517.0) - 0.5;
        colour += grain * 0.030 * (1.0 - 0.7 * luma);
        gl_FragColor = vec4(colour, 1.0);
      }`});return{pass:o,update(l){o.uniforms.uTime.value=l}}}function mx(o,l,r=256){const c=new Mg(r,{type:il,generateMipmaps:!1}),s=new Sg(.01,30,c);s.coordinateSystem=o.coordinateSystem,s.updateCoordinateSystem();const f=new dp(o);let h=null,v=-1;const m=new ot(Number.NaN,0,0);let d=-1/0;return{update(x,b,T,A,R,L){if(!x)return v=-1,m.x=Number.NaN,null;if(v<0&&(Number.isNaN(m.x)||m.distanceTo(b)>T||L-d>5)){v=0,s.position.copy(b);for(const j of s.children)j.near=A,j.far=R,j.updateProjectionMatrix();s.updateMatrixWorld(!0)}if(v>=0&&v<6){const S=o.getRenderTarget(),j=o.getActiveCubeFace(),P=o.getActiveMipmapLevel(),k=o.xr.enabled;o.xr.enabled=!1,o.setRenderTarget(c,v),o.render(l,s.children[v]),o.setRenderTarget(S,j,P),o.xr.enabled=k,v+=1}else if(v===6){const S=f.fromCubemap(c.texture);h?.dispose(),h=S,m.copy(s.position),d=L,v=-1}return h?h.texture:null},dispose(){h?.dispose(),c.dispose(),f.dispose()}}}function _n(o,l=!1){const r=o[0].index!==null,c=new Set(Object.keys(o[0].attributes)),s=new Set(Object.keys(o[0].morphAttributes)),f={},h={},v=o[0].morphTargetsRelative,m=new $t;let d=0;for(let x=0;x<o.length;++x){const b=o[x];let T=0;if(r!==(b.index!==null))return console.error("THREE.BufferGeometryUtils: .mergeGeometries() failed with geometry at index "+x+". All geometries must have compatible attributes; make sure index attribute exists among all geometries, or in none of them."),null;for(const A in b.attributes){if(!c.has(A))return console.error("THREE.BufferGeometryUtils: .mergeGeometries() failed with geometry at index "+x+'. All geometries must have compatible attributes; make sure "'+A+'" attribute exists among all geometries, or in none of them.'),null;f[A]===void 0&&(f[A]=[]),f[A].push(b.attributes[A]),T++}if(T!==c.size)return console.error("THREE.BufferGeometryUtils: .mergeGeometries() failed with geometry at index "+x+". Make sure all geometries have the same number of attributes."),null;if(v!==b.morphTargetsRelative)return console.error("THREE.BufferGeometryUtils: .mergeGeometries() failed with geometry at index "+x+". .morphTargetsRelative must be consistent throughout all geometries."),null;for(const A in b.morphAttributes){if(!s.has(A))return console.error("THREE.BufferGeometryUtils: .mergeGeometries() failed with geometry at index "+x+".  .morphAttributes must be consistent throughout all geometries."),null;h[A]===void 0&&(h[A]=[]),h[A].push(b.morphAttributes[A])}if(l){let A;if(r)A=b.index.count;else if(b.attributes.position!==void 0)A=b.attributes.position.count;else return console.error("THREE.BufferGeometryUtils: .mergeGeometries() failed with geometry at index "+x+". The geometry must have either an index or a position attribute"),null;m.addGroup(d,A,x),d+=A}}if(r){let x=0;const b=[];for(let T=0;T<o.length;++T){const A=o[T].index;for(let R=0;R<A.count;++R)b.push(A.getX(R)+x);x+=o[T].attributes.position.count}m.setIndex(b)}for(const x in f){const b=np(f[x]);if(!b)return console.error("THREE.BufferGeometryUtils: .mergeGeometries() failed while trying to merge the "+x+" attribute."),null;m.setAttribute(x,b)}for(const x in h){const b=h[x][0].length;if(b!==0){m.morphAttributes=m.morphAttributes||{},m.morphAttributes[x]=[];for(let T=0;T<b;++T){const A=[];for(let L=0;L<h[x].length;++L)A.push(h[x][L][T]);const R=np(A);if(!R)return console.error("THREE.BufferGeometryUtils: .mergeGeometries() failed while trying to merge the "+x+" morphAttribute."),null;m.morphAttributes[x].push(R)}}}return m}function np(o){let l,r,c,s=-1,f=0;for(let d=0;d<o.length;++d){const x=o[d];if(l===void 0&&(l=x.array.constructor),l!==x.array.constructor)return console.error("THREE.BufferGeometryUtils: .mergeAttributes() failed. BufferAttribute.array must be of consistent array types across matching attributes."),null;if(r===void 0&&(r=x.itemSize),r!==x.itemSize)return console.error("THREE.BufferGeometryUtils: .mergeAttributes() failed. BufferAttribute.itemSize must be consistent across matching attributes."),null;if(c===void 0&&(c=x.normalized),c!==x.normalized)return console.error("THREE.BufferGeometryUtils: .mergeAttributes() failed. BufferAttribute.normalized must be consistent across matching attributes."),null;if(s===-1&&(s=x.gpuType),s!==x.gpuType)return console.error("THREE.BufferGeometryUtils: .mergeAttributes() failed. BufferAttribute.gpuType must be consistent across matching attributes."),null;f+=x.count*r}const h=new l(f),v=new Qt(h,r,c);let m=0;for(let d=0;d<o.length;++d){const x=o[d];if(x.isInterleavedBufferAttribute){const b=m/r;for(let T=0,A=x.count;T<A;T++)for(let R=0;R<r;R++){const L=x.getComponent(T,R);v.setComponent(T+b,R,L)}}else h.set(x.array,m);m+=x.count*r}return s!==void 0&&(v.gpuType=s),v}function Fp(o){const l=atob(o),r=new Uint8Array(l.length);for(let c=0;c<l.length;c+=1)r[c]=l.charCodeAt(c);return r}function mh(o){const l=Fp(o);return new Float32Array(l.buffer,l.byteOffset,l.byteLength>>2)}function ph(o,l,r){const c=[];for(const f of o??[]){if(f.lod!==l)continue;const h=mh(f.positions),v=f.heightMetres*r,m=new Float32Array(h.length);for(let b=0;b<h.length;b+=1)m[b]=h[b]*v;const d=Fp(f.indices),x=new $t;x.setAttribute("position",new Qt(m,3)),x.setAttribute("normal",new Qt(mh(f.normals).slice(),3)),x.setAttribute("color",new Qt(mh(f.colors).slice(),3)),x.setIndex(new Qt(new Uint16Array(d.buffer.slice(d.byteOffset,d.byteOffset+d.byteLength)),1)),x.computeBoundingSphere(),c.push(x)}if(!c.length){const f=new Tg(3.8*r,18*r,5,1);f.translate(0,9*r,0);const h=new Float32Array(f.attributes.position.count*3);for(let v=0;v<h.length;v+=3)h[v]=.02,h[v+1]=.05,h[v+2]=.02;f.setAttribute("color",new Qt(h,3)),c.push(f)}const s=new Xe({vertexColors:!0,roughness:.94,metalness:0});return{geometries:c,material:s,dispose(){for(const f of c)f.dispose();s.dispose()}}}function px(o){let l=o>>>0;return()=>(l=Math.imul(l,1664525)+1013904223>>>0,l/4294967296)}function vx(o){const l=px(2135587861),r=[],c=[],s=[],f=9;for(let v=0;v<f;v+=1){const m=v/f*Math.PI*2+l()*.6,d=(.2+l()*.24)*o,x=(.011+l()*.008)*o,b=(.05+l()*.16)*o,T=l()*.05*o,A=Math.cos(m),R=Math.sin(m),L=-R,S=A,j=A*T,P=R*T,k=.85+l()*.3,_=3,$=[];for(let le=0;le<=_;le+=1){const W=le/_;$.push({x:j+A*b*W*W,y:d*W-d*.1*W*W,z:P+R*b*W*W,w:x*(1-W*W*.92),v:(.38+.62*W)*k})}const Z=(le,W)=>{r.push(le.x+L*le.w*W,le.y,le.z+S*le.w*W);const J=new ot(A*.35+L*W*.25,1,R*.35+S*W*.25).normalize();c.push(J.x,J.y,J.z),s.push(le.v*.9,le.v,le.v*(.62+.2*(1-le.v)))};for(let le=0;le<_;le+=1){const W=$[le],J=$[le+1];le===_-1?(Z(W,-1),Z(W,1),Z(J,0)):(Z(W,-1),Z(W,1),Z(J,1),Z(W,-1),Z(J,1),Z(J,-1))}}const h=new $t;return h.setAttribute("position",new ct(r,3)),h.setAttribute("normal",new ct(c,3)),h.setAttribute("color",new ct(s,3)),h}function gx(o){const l=new js(.5*o,11,8),r=l.attributes.position,c=new Float32Array(r.count*3);for(let s=0;s<r.count;s+=1){const f=r.getX(s)/o,h=r.getY(s)/o,v=r.getZ(s)/o,m=.86+.2*Math.sin(f*19+v*7)*Math.cos(v*17-h*9)+.1*Math.sin(h*31+f*23);r.setXYZ(s,f*m*1.15*o,Math.max(-.05,h*m*.78+.3)*o,v*m*1.15*o);const d=Ve.clamp(h+.5,0,1),x=.5+.5*Math.sin(f*57+h*43)*Math.sin(v*61-h*37),b=.42+.5*d+.3*x;c[s*3]=b*.82,c[s*3+1]=b,c[s*3+2]=b*.55}return l.setAttribute("color",new Qt(c,3)),l.computeVertexNormals(),l}function yx(o){const l=[],r=[],c=.24*o,s=.006*o;for(const[m,d]of[[1,0],[0,1]]){l.push(-m*s,0,-d*s,m*s,0,d*s,m*s*.6,c,d*s*.6),l.push(-m*s,0,-d*s,m*s*.6,c,d*s*.6,-m*s*.6,c,-d*s*.6);for(let x=0;x<6;x+=1)r.push(.16,.42,.06)}const f=.034*o;for(let m=0;m<5;m+=1){const d=m/5*Math.PI*2,x=(m+.5)/5*Math.PI*2,b=(m+1)/5*Math.PI*2;l.push(0,c+.004*o,0),l.push(Math.cos(d)*f*.6,c+.01*o,Math.sin(d)*f*.6),l.push(Math.cos(x)*f,c+.012*o,Math.sin(x)*f),l.push(0,c+.004*o,0),l.push(Math.cos(x)*f,c+.012*o,Math.sin(x)*f),l.push(Math.cos(b)*f*.6,c+.01*o,Math.sin(b)*f*.6);for(let T=0;T<6;T+=1)r.push(T%3===0?.55:1,T%3===0?.42:1,T%3===0?.1:1)}const h=new $t;h.setAttribute("position",new ct(l,3)),h.setAttribute("color",new ct(r,3)),h.computeVertexNormals();const v=h.attributes.normal;for(let m=0;m<v.count;m+=1)v.setXYZ(m,0,1,0);return h}function xx(o,l){const r=new Aa,c=[],s=[],f=(J,ye,Me)=>{const G=new Xe({vertexColors:!0,roughness:Me,metalness:0,side:it,transparent:!1});c.push(G),s.push(J);const N=new Pa(J,G,ye);return N.instanceMatrix.setUsage(ru),N.count=0,N.frustumCulled=!1,N.castShadow=!1,N.receiveShadow=!0,r.add(N),{mesh:N,capacity:ye,count:0}},h=f(vx(o),4e4,1),v=f(gx(o),4e3,.95),m=f(yx(o),9e3,.8),d=[h,v,m];r.visible=!1;let x=Number.POSITIVE_INFINITY,b=Number.POSITIVE_INFINITY,T=0,A=0,R=0;const L=new In,S=new cu,j=new Nh,P=new ot,k=new ot,_=new Lt,$=new ot(0,1,0),Z=[16052454,16177226,14243215,9071568,15764028],le=(J,ye,Me)=>J.count>=J.capacity?!1:(J.mesh.setMatrixAt(J.count,ye),J.mesh.setColorAt(J.count,Me),J.count+=1,!0),W=(J,ye,Me,G)=>{const N=J/o*ye,se=Ve.clamp(N*.62,10,130),ne=se<=22?.42:se<=50?.75:se<=90?1.25:1.9,U=Math.hypot(Me-x,G-b)/o,K=Math.abs(se-T)/Math.max(1,T);if(U<ne*4&&K<.12&&A===ne)return;x=Me,b=G,T=se,A=ne;for(const ke of d)ke.count=0;const B=(x+1.6)/o,ee=(b+1.6)/o,be=Math.floor((B-se)/ne),C=Math.ceil((B+se)/ne),Q=Math.floor((ee-se)/ne),me=Math.ceil((ee+se)/ne),F=l.hash01,ve=Math.max(1.5,ne)*o,Ee=34;for(let ke=Q;ke<=me;ke+=1)for(let ue=be;ue<=C;ue+=1){const Ke=(ue+.08+F(ue,ke,101)*.84)*ne,I=(ke+.08+F(ue,ke,102)*.84)*ne,De=Ke-B,E=I-ee,Pe=Math.hypot(De,E);if(Pe>se)continue;const Je=-1.6+Ke*o,tt=-1.6+I*o;if(Je<=-1.6||Je>=1.6||tt<=-1.6||tt>=1.6||l.excluded(Je,tt)>48||l.water(Je,tt)>24||l.elevation01(Je,tt)>.8)continue;const Ft=l.height(Je,tt),It=Math.hypot(l.height(Je+ve,tt)-l.height(Je-ve,tt),l.height(Je,tt+ve)-l.height(Je,tt-ve))/(2*ve);if(It>.85)continue;const ia=l.forest(Je,tt)/255,na=Math.floor(Ke/Ee),hn=Math.floor(I/Ee),Na=F(na,hn,111),Et=F(na,hn,112)>.9,wo=F(na,hn,113)>.86,ra=1-Ve.smoothstep(Pe,se*.72,se);if(ra<=.02)continue;const Da=(Et?.1:1)*(1-Ve.smoothstep(It,.35,.85))*(1-ia*.45);if(F(ue,ke,103)>Da*ra)continue;const Wa=F(ue,ke,104)*Math.PI*2,dn=(F(ue,ke,105)-.5)*.22;S.setFromEuler(j.set(dn,Wa,dn*.7));const ka=(.7+F(ue,ke,106)*.85)*(.6+.4*ra)*(1.12-Na*.32);if(P.set(Je,Ft,tt),k.set(ka*(.85+F(ue,ke,107)*.5),ka,ka*(.85+F(ue,ke,108)*.5)),L.compose(P,S,k),_.setHSL(.245-Na*.125+(F(ue,ke,109)-.5)*.03,.34+(1-Na)*.18,.25+F(ue,ke,110)*.14+Na*.05),le(h,L,_),!Et&&Na<.55&&ia<.5&&F(ue,ke,120)>.93&&ra>.4){const Ja=F(ue,ke,121)*Math.PI*2;S.setFromAxisAngle($,Ja),P.set(Je+(F(ue,ke,122)-.5)*ne,Ft,tt+(F(ue,ke,123)-.5)*ne);const pn=.8+F(ue,ke,124)*.7;k.set(pn,pn,pn),L.compose(P,S,k),_.setHex(Z[Math.floor(F(na,hn,125)*Z.length)%Z.length]),le(m,L,_)}const mn=(wo?.16:.006)+ia*.03;if(!Et&&F(ue,ke,130)<mn&&ra>.55&&It<.6){const Ja=(.7+F(ue,ke,131)*1.5)*(wo?1.1:.9);S.setFromAxisAngle($,F(ue,ke,132)*Math.PI*2),P.set(Je,Ft-.04*o,tt),k.set(Ja*(.9+F(ue,ke,133)*.4),Ja*(.75+F(ue,ke,134)*.5),Ja*(.9+F(ue,ke,135)*.4)),L.compose(P,S,k),_.setHSL(.27-Na*.09+(F(ue,ke,136)-.5)*.05,.4,.13+F(ue,ke,137)*.09),le(v,L,_)}}for(const ke of d)ke.mesh.count=ke.count,ke.mesh.instanceMatrix.needsUpdate=!0,ke.mesh.instanceColor&&(ke.mesh.instanceColor.needsUpdate=!0)};return{group:r,setFade(J){R=J,r.visible=R>.001},update(J,ye,Me,G){R<=.001||W(J,ye,Me,G)},dispose(){for(const J of s)J.dispose();for(const J of c)J.dispose();r.removeFromParent()}}}const pu=.21,go=[1040,560],qp=12,zh=6,Gp=2.5;var ki=(o=>(o[o.Cotton=0]="Cotton",o[o.Maize=1]="Maize",o[o.Wheat=2]="Wheat",o[o.Stubble=3]="Stubble",o[o.Soil=4]="Soil",o[o.Alfalfa=5]="Alfalfa",o))(ki||{});function lu(o){return o-Math.floor(o)}function vh(o,l){let r=lu(o*.1031),c=lu(l*.1031),s=lu(o*.1031);const f=r*(c+33.33)+c*(s+33.33)+s*(r+33.33);return r+=f,c+=f,s+=f,lu((r+c)*s)}function wx(o){return o<.34?0:o<.54?1:o<.68?2:o<.78?3:o<.86?4:5}function op(o,l){const r=Math.cos(pu),c=Math.sin(pu),s=r*o+c*l,f=-c*o+r*l,h=Math.floor(s/go[0]),v=Math.floor(f/go[1]),m=s-h*go[0],d=f-v*go[1],x=3+Math.floor(vh(h,v)*3),b=go[1]/x,T=Math.floor(d/b),A=vh(h+17,v-5)>.5,R=A&&m>go[0]*.5?1:0,L=wx(vh(h*8+T,v*8+R*4+1)),S=Math.min(d,go[1]-d),j=Math.min(Math.abs(d-T*b),Math.abs(d-(T+1)*b)),P=Math.min(m,go[0]-m,A?Math.abs(m-go[0]*.5):1/0),k=S<qp+zh||j<Gp*.5+.6||P<zh*.5+.6;return{crop:L,margin:k,rowAngle:-pu}}const bx=`
const float FARM_ANGLE = ${pu.toFixed(4)};
const vec2 FARM_BLOCK = vec2(${go[0].toFixed(1)}, ${go[1].toFixed(1)});
const float FARM_BELT = ${qp.toFixed(1)};
const float FARM_ROAD = ${zh.toFixed(1)};
const float FARM_BUND = ${Gp.toFixed(1)};
float fHash(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
// A line \`half\` wide at distance \`d\`, antialiased by the pixel \`fw\`, and
// averaged to its share of a \`period\` once the pixel outgrows it.
float farmLine(float d, float halfW, float fw, float period) {
  float m = clamp((halfW - d) / max(fw, 1e-3) + 0.5, 0.0, 1.0);
  return mix(m, min(1.0, 2.0 * halfW / period), smoothstep(halfW, halfW * 5.0, fw));
}
vec3 farmCrop(float h, vec2 q, float foot) {
  // Rows along the block, and a plant's worth of grain within them.
  float rowsNear = 1.0 - smoothstep(0.12, 0.5, foot);
  float rows = 0.5 + 0.5 * sin(q.y * 8.27);
  float tone = 0.86 + 0.28 * dFbm(q / 55.0) + 0.10 * (dNoise(q / 6.0) - 0.5) * (1.0 - smoothstep(2.0, 8.0, foot));
  vec3 soil = vec3(0.16, 0.115, 0.075);
  vec3 c;
  if (h < 0.34) {
    c = mix(soil * 1.1, vec3(0.075, 0.115, 0.042), 0.55 + 0.45 * mix(0.8, rows, rowsNear));
  } else if (h < 0.54) {
    c = mix(soil, vec3(0.048, 0.082, 0.028), 0.75 + 0.25 * mix(0.85, rows, rowsNear));
  } else if (h < 0.68) {
    c = vec3(0.36, 0.28, 0.115) * (0.92 + 0.12 * dNoise(q / 1.5));
  } else if (h < 0.78) {
    float bales = (1.0 - smoothstep(0.0, 0.5, abs(fract(q.y / 9.0) - 0.5) * 9.0)) * rowsNear;
    c = mix(vec3(0.33, 0.28, 0.17), vec3(0.42, 0.36, 0.21), 0.5 + 0.5 * sin(q.y * 2.1)) * (1.0 + 0.2 * bales);
  } else if (h < 0.86) {
    float furrow = 0.5 + 0.5 * sin(q.y * 6.28 / 0.9);
    c = soil * (0.82 + 0.3 * mix(0.5, furrow, rowsNear));
  } else {
    c = vec3(0.085, 0.13, 0.05) * (0.9 + 0.2 * dNoise(q / 3.0));
  }
  return c * tone;
}
vec3 farmColour(vec2 p, float foot) {
  float c = cos(FARM_ANGLE), s = sin(FARM_ANGLE);
  vec2 q = vec2(c * p.x + s * p.y, -s * p.x + c * p.y);
  vec2 b = floor(q / FARM_BLOCK);
  vec2 f = q - b * FARM_BLOCK;
  float strips = 3.0 + floor(fHash(b) * 3.0);
  float width = FARM_BLOCK.y / strips;
  float strip = floor(f.y / width);
  bool halves = fHash(b + vec2(17.0, -5.0)) > 0.5;
  float split = halves && f.x > FARM_BLOCK.x * 0.5 ? 1.0 : 0.0;
  vec3 col = farmCrop(fHash(vec2(b.x * 8.0 + strip, b.y * 8.0 + split * 4.0 + 1.0)), q, foot);
  // From far off a strip is narrower than a pixel: its crops average.
  vec3 mean = vec3(0.13, 0.13, 0.07);
  col = mix(col, mean, smoothstep(width * 0.25, width * 1.2, foot));
  // Bunds between strips, the road across a halved block, block ends.
  float bund = min(abs(f.y - strip * width), abs(f.y - (strip + 1.0) * width));
  col = mix(col, vec3(0.19, 0.16, 0.115), farmLine(bund, FARM_BUND * 0.5, foot, width));
  float end = min(f.x, FARM_BLOCK.x - f.x);
  if (halves) end = min(end, abs(f.x - FARM_BLOCK.x * 0.5));
  col = mix(col, vec3(0.23, 0.205, 0.165), farmLine(end, FARM_ROAD * 0.5, foot, FARM_BLOCK.x * (halves ? 0.5 : 1.0)));
  // A block's long sides: the farm road, then the shelterbelt on the line.
  float edge = min(f.y, FARM_BLOCK.y - f.y);
  col = mix(col, vec3(0.23, 0.205, 0.165), farmLine(abs(edge - FARM_BELT * 0.5 - FARM_ROAD * 0.5), FARM_ROAD * 0.5, foot, FARM_BLOCK.y));
  float crowns = 0.55 + 0.9 * dNoise(q / vec2(4.5, 3.2)) * (1.0 - smoothstep(1.0, 4.0, foot)) + 0.2 * (dNoise(q / 40.0) - 0.5);
  vec3 belt = vec3(0.032, 0.058, 0.026) * mix(1.0, crowns, 1.0 - smoothstep(2.0, 6.0, foot));
  col = mix(col, belt, farmLine(edge, FARM_BELT * 0.5, foot, FARM_BLOCK.y));
  // The belt's shadow on the strip on its away side.
  float shade = farmLine(abs(f.y - FARM_BELT * 0.5 - 4.0), 4.0, foot, FARM_BLOCK.y) * step(FARM_BELT * 0.5, f.y);
  return col * (1.0 - 0.35 * shade);
}
`;class Ql{positions=[];indices=[];quad(l,r,c,s){const f=this.positions.length/3;this.positions.push(...l,...r,...c,...s),this.indices.push(f,f+1,f+2,f,f+2,f+3)}geometry(){const l=new $t;return l.setAttribute("position",new ct(this.positions,3)),l.setIndex(this.indices),l.computeVertexNormals(),l}get empty(){return this.positions.length===0}}function su(o,l,r,c,s){o.quad(l,r,c,s),o.quad(s,c,r,l)}function Mx(o,l){const r=new Aa,c=[],s=l.worldSizeKm*.5,f=new Cg({color:2828840});for(const h of o){const v=[];h.pathKm.forEach(([x,b],T)=>{const A=(x-s)*1e3*l.metresToScene,R=(b-s)*1e3*l.metresToScene;v.push(A,l.terrainHeightAt(A,R)+(Math.max(h.fillM[T],0)+6)*l.metresToScene,R)});const m=new $t;m.setAttribute("position",new ct(v,3)),c.push(m);const d=new _g(m,f);d.frustumCulled=!1,r.add(d)}return{group:r,geometries:c,materials:[f]}}function Sx(o,l){const r=new Aa,c=[],s=[],f=l.metresToScene,h=l.worldSizeKm*.5,v=l.layer(8223346,-3),m=l.layer(7038033,-2,{side:it}),d=l.layer(11118238,-3,{side:it}),x=l.layer(4934992,-5,{metalness:.6,roughness:.4}),b=l.layer(12170926,-4),T=l.layer(14014682,-4,{side:it}),A=l.layer(13618372,-3,{side:it});s.push(v,m,d,x,b,T,A);for(const R of o){const L=R.pathKm.length;if(L<2)continue;const S=R.pathKm.map(([ne,U],K)=>{const B=(ne-h)*1e3*f,ee=(U-h)*1e3*f,be=l.terrainHeightAt(B,ee),C=Math.max(R.designM[K]-R.groundM[K],0);return{x:B,z:ee,y0:be,fill:C,structure:R.structure[K],s:R.sM[K]}}),j=S.map((ne,U)=>{const K=S[Math.max(0,U-1)],B=S[Math.min(L-1,U+1)],ee=Math.max(1e-12,Math.hypot(B.x-K.x,B.z-K.z));return{tx:(B.x-K.x)/ee,tz:(B.z-K.z)/ee}}),P=(ne,U,K)=>{const B=S[ne],ee=j[ne];return[B.x+-ee.tz*U*f,B.y0+(B.fill+K)*f,B.z+ee.tx*U*f]},k=new Ql,_=new Ql,$=new Ql,Z=new Ql,le=new Ql,W=new Ql,J=new Ql,ye=R.formationWidthM*.5,Me=R.trackSpacingM*.5;for(let ne=0;ne+1<L;ne+=1){const U=ne+1,K=S[ne].structure>=3&&S[ne].structure<=4,B=K?.5:.3;k.quad(P(ne,-ye,B),P(ne,ye,B),P(U,ye,B),P(U,-ye,B));for(const ee of[-1,1]){if(!K&&S[ne].fill>.4){const be=S[ne].fill*1.5+.6,C=S[U].fill*1.5+.6,Q=(me,F)=>[P(me,ee*(ye+F),0)[0],S[me].y0-.2*f,P(me,ee*(ye+F),0)[2]];_.quad(P(ne,ee*ye,B),Q(ne,be),Q(U,C),P(U,ee*ye,B))}if(K){const be=C=>Math.max(0,Math.min(S[C].fill,2.5));$.quad(P(ne,ee*ye,B),P(U,ee*ye,B),P(U,ee*ye,-be(U)),P(ne,ee*ye,-be(ne)))}for(const be of[-1,1]){const C=Me*ee+be*.75;Z.quad(P(ne,C-.06,B+.2),P(ne,C+.06,B+.2),P(U,C+.06,B+.2),P(U,C-.06,B+.2))}}}const G=new Ql;let N=Math.ceil(S[0].s/32.6)*32.6;for(let ne=0;ne+1<L;ne+=1)for(;N<=S[ne+1].s;){if(S[ne].structure>=3&&S[ne].structure<=4&&S[ne].fill>3){const U=(N-S[ne].s)/Math.max(1e-6,S[ne+1].s-S[ne].s),K=S[ne].x+(S[ne+1].x-S[ne].x)*U,B=S[ne].z+(S[ne+1].z-S[ne].z)*U,ee=l.terrainHeightAt(K,B),be=ee+(S[ne].fill-.5)*f,C=j[ne].tx,Q=j[ne].tz,me=(F,pe,ve)=>[K+C*F*f-Q*pe*f,ve,B+Q*F*f+C*pe*f];for(const[F,pe,ve,Ee]of[[-1.3,-3,1.3,-3],[1.3,-3,1.3,3],[1.3,3,-1.3,3],[-1.3,3,-1.3,-3]])G.quad(me(F,pe,ee),me(ve,Ee,ee),me(ve,Ee,be),me(F,pe,be))}N+=32.6}for(const ne of R.stations){const U=ne.plan.sM,K=ne.plan.platformLengthM;let B=S.findIndex(E=>E.s>=U-K/2),ee=S.findIndex(E=>E.s>=U+K/2);if(B<0||ee<0)continue;B=Math.max(0,B),ee=Math.max(B+1,ee);const be=ne.plan.tracks>=4,C=be?[[-16.25,-4.25],[4.25,16.25]]:[[-(Me+9.75),-(Me+1.75)],[Me+1.75,Me+9.75]];for(let E=B;E<ee;E+=1)for(const[Pe,Je]of C)le.quad(P(E,Pe,1.35),P(E,Je,1.35),P(E+1,Je,1.35),P(E+1,Pe,1.35)),W.quad(P(E,Pe-1,6.5),P(E,Je+1,6.5),P(E+1,Je+1,6.5),P(E+1,Pe-1,6.5));const Q=Math.floor((B+ee)/2),me=ne.plan.buildingSide>=0?1:-1,F=(be?38:Me+12+20)*me,pe=be?150:60,ve=be?38:20,Ee=be?17:8.5,ke=P(Q,F,0),ue=j[Q],Ke=(E,Pe,Je)=>[ke[0]+ue.tx*E*f-ue.tz*Pe*f,Je,ke[2]+ue.tz*E*f+ue.tx*Pe*f],I=S[Q].y0,De=[[-pe/2,-ve/2],[pe/2,-ve/2],[pe/2,ve/2],[-pe/2,ve/2]];for(let E=0;E<4;E+=1){const[Pe,Je]=De[E],[tt,Ct]=De[(E+1)%4];J.quad(Ke(Pe,Je,I),Ke(tt,Ct,I),Ke(tt,Ct,I+Ee*f),Ke(Pe,Je,I+Ee*f))}J.quad(Ke(-pe/2-1,-ve/2-1,I+Ee*f),Ke(pe/2+1,-ve/2-1,I+Ee*f),Ke(pe/2+1,ve/2+1,I+Ee*f),Ke(-pe/2-1,ve/2+1,I+Ee*f))}const se=(ne,U,K)=>{if(ne.empty)return;const B=ne.geometry();c.push(B);const ee=new mt(B,U);ee.renderOrder=K,ee.frustumCulled=!1,r.add(ee)};se(_,m,2),se(k,v,3),se($,d,3),se(G,d,3),se(Z,x,5),se(le,b,4),se(W,T,5),se(J,A,4)}return{group:r,geometries:c,materials:s}}const Tx={0:[0,1,2,4,5,6],1:[2,5],2:[0,2,3,4,6],3:[0,2,3,5,6],4:[1,2,3,5],5:[0,1,3,5,6],6:[0,1,3,4,5,6],7:[0,2,5],8:[0,1,2,3,4,5,6],9:[0,1,2,3,5,6]},Cx=[[0,6,10.4,12],[0,1.6,6,12],[4.4,6,6,12],[0,6,5.2,6.8],[0,1.6,0,6],[4.4,6,0,6],[0,6,0,1.6]];function _x(o,l){const r=new Aa,c=[],s=[],f=l.metresToScene,h=l.worldSizeKm*.5,[v,m]=o.axis,[d,x]=o.normal,b=(F,pe)=>{const ve=o.centre.x_km+(F*v+pe*d)/1e3,Ee=o.centre.y_km+(F*m+pe*x)/1e3;return[(ve-h)*1e3*f,(Ee-h)*1e3*f]},[T,A]=b(0,0),R=l.terrainHeightAt(T,A),L=new Map,S=(F,pe,ve,Ee,ke)=>{let ue=L.get(F);if(!ue){const Ke=l.layer(pe,ve,{side:it,...ke});s.push(Ke),ue={batch:new Ql,material:Ke,order:Ee},L.set(F,ue)}return ue.batch},j=(F,pe,ve,Ee,ke,ue)=>{const Ke=(I,De)=>{const[E,Pe]=b(I,De);return[E,R+ue*f,Pe]};su(F,Ke(pe,Ee),Ke(ve,Ee),Ke(ve,ke),Ke(pe,ke))},P=(F,pe,ve,Ee,ke)=>{const ue=ve[0]-pe[0],Ke=ve[1]-pe[1],I=Math.max(1e-6,Math.hypot(ue,Ke)),De=-Ke/I*Ee*.5,E=ue/I*Ee*.5,Pe=(Je,tt)=>{const[Ct,Ft]=b(Je,tt);return[Ct,R+ke*f,Ft]};su(F,Pe(pe[0]-De,pe[1]-E),Pe(pe[0]+De,pe[1]+E),Pe(ve[0]+De,ve[1]+E),Pe(ve[0]-De,ve[1]-E))},k=(F,pe,ve,Ee,ke,ue,Ke=0)=>{const I=(E,Pe,Je)=>{const[tt,Ct]=b(E,Pe);return[tt,R+(Ke+Je)*f,Ct]},De=[[pe,Ee],[ve,Ee],[ve,ke],[pe,ke]];for(let E=0;E<4;E+=1){const[Pe,Je]=De[E],[tt,Ct]=De[(E+1)%4];su(F,I(Pe,Je,0),I(tt,Ct,0),I(tt,Ct,ue),I(Pe,Je,ue))}su(F,I(pe,Ee,ue),I(ve,Ee,ue),I(ve,ke,ue),I(pe,ke,ue))},_=o.runwayLengthM*.5,$=o.runwayWidthM,Z=S("shoulder",5000528,-2,2);j(Z,-_,_,-o.pavedWidthM/2,o.pavedWidthM/2,.05);const le=S("asphalt",3618875,-3,3);j(le,-_,_,-$/2,$/2,.07);const W=S("paint",15658730,-6,6,{emissive:2236962});j(W,-_,_,-$/2+.9,-$/2+1.8,.1),j(W,-_,_,$/2-1.8,$/2-.9,.1);for(let F=-_+12;F+30<_-12;F+=50)j(W,F,F+30,-.45,.45,.1);const J=o.code.startsWith("3")?8:12;for(const F of[-1,1]){const pe=-F,ve=Ke=>F*_+pe*Ke;for(let Ke=0;Ke<J;Ke+=1){const I=-$/2+1.8+($-3.6)/J*(Ke+.5)-.9,De=6;j(W,Math.min(ve(De),ve(De+30)),Math.max(ve(De),ve(De+30)),I,I+1.8,.1)}const Ee=400;for(const Ke of[-1,1]){const I=Ke*9;j(W,Math.min(ve(Ee),ve(Ee+45)),Math.max(ve(Ee),ve(Ee+45)),I-3,I+3,.1)}for(let Ke=0;Ke<3;Ke+=1){const I=150*(Ke+1)+400;if(!(I+22.5>_))for(const De of[-1,1])for(let E=0;E<=2-Ke;E+=1){const Pe=De*(6+3.6*E);j(W,Math.min(ve(I),ve(I+22.5)),Math.max(ve(I),ve(I+22.5)),Pe-.9,Pe+.9,.1)}}const ke=F<0?o.designatorHi:o.designatorLo,ue=50;[...ke].forEach((Ke,I)=>{for(const De of Tx[Ke]??[]){const[E,Pe,Je,tt]=Cx[De],Ct=ue+Je,Ft=ue+tt,It=(I-(ke.length-1)/2)*9-3+E,ia=(I-(ke.length-1)/2)*9-3+Pe;j(W,Math.min(ve(Ct),ve(Ft)),Math.max(ve(Ct),ve(Ft)),It,ia,.1)}})}const ye=S("taxi",4539978,-3,3),Me=S("yellow",14202674,-6,6),G=o.taxiwayZ,N=o.taxiwayWidthM;j(ye,-_+60,_-60,G-N/2,G+N/2,.07),j(Me,-_+60,_-60,G-.1,G+.1,.1);for(const F of o.links)P(ye,F.from,F.to,N,.07),P(Me,F.from,F.to,.2,.1);const se=S("apron",10197395,-3,3);j(se,o.apron.x0,o.apron.x1,o.apron.z0,o.apron.z1,.07);for(const[F,pe]of o.stands)P(Me,[F,o.apron.z0+6],[F,pe-10],.25,.1);const ne=S("carpark",6184802,-3,3);j(ne,o.carPark.x0,o.carPark.x1,o.carPark.z0,o.carPark.z1,.07);const U=S("white",14605526,-1,4),K=S("glass",5205894,-1,4,{metalness:.4,roughness:.2}),B=S("grey",9409689,-1,4),ee=o.terminal;k(U,ee.x0,ee.x1,ee.z0,ee.z1,ee.heightM,0),k(K,ee.x0-.2,ee.x1+.2,ee.z0-.2,ee.z1+.2,ee.heightM*.45,ee.heightM*.25);for(const[F]of o.stands)k(B,F-1.5,F+1.5,o.apron.z1-38,ee.z0,.3,4.5);const be=o.tower;k(U,be.x0+4,be.x1-4,be.z0+4,be.z1-4,be.heightM-7,0),k(K,be.x0-3,be.x1+3,be.z0-3,be.z1+3,6,be.heightM-7),k(B,be.x0-3.5,be.x1+3.5,be.z0-3.5,be.z1+3.5,.6,be.heightM-1);for(const F of o.hangars)k(B,F.x0,F.x1,F.z0,F.z1,F.heightM,0);o.stands.forEach(([F,pe],ve)=>{ve%2!==1&&(k(U,F-2,F+2,pe-18,pe+18,4,1.2),k(U,F-17.9,F+17.9,pe-4,pe-1,.4,1.8),k(U,F-.2,F+.2,pe+13,pe+18,5,1.2+2.5))});const C=S("fence",3159098,-6,6),Q=o.fence;for(const[F,pe,ve,Ee]of[[Q.x0,Q.x1,Q.z0,Q.z0],[Q.x0,Q.x1,Q.z1,Q.z1],[Q.x0,Q.x0,Q.z0,Q.z1],[Q.x1,Q.x1,Q.z0,Q.z1]])P(C,[F,ve],[pe,Ee],.5,.12);const me=S("lights",16774080,-6,6,{emissive:16774080,emissiveIntensity:.9});for(const F of[-1,1]){for(let ve=60;ve<=900;ve+=30){const Ee=F*(_+ve);j(me,Ee-.4,Ee+.4,-2.5,2.5,.5)}const pe=F*(_+300);j(me,pe-.4,pe+.4,-15,15,.5),j(me,F*(_+150)-.4,F*(_+150)+.4,-11,11,.5)}for(const{batch:F,material:pe,order:ve}of L.values()){const Ee=F.geometry();c.push(Ee);const ke=new mt(Ee,pe);ke.renderOrder=ve,ke.frustumCulled=!1,r.add(ke)}return{group:r,geometries:c,materials:s}}function lp(o){const l=atob(o),r=new Uint8Array(l.length);for(let c=0;c<l.length;c+=1)r[c]=l.charCodeAt(c);return new Float32Array(r.buffer)}function Wl(o){const l=atob(o),r=new Uint8Array(l.length);for(let c=0;c<l.length;c+=1)r[c]=l.charCodeAt(c);return r}const sp=`
  varying vec2 vUv;
  void main() {
    vUv = uv;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`,ip=`
  precision highp float;
  varying vec2 vUv;
  uniform float uTime;
  uniform float uCoverage;
  uniform vec2 uWind;
  uniform vec3 uSunColor;
  uniform float uShadowMode;

  float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
  }
  float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
  }
  float fbm(vec2 p) {
    float value = 0.0;
    float amplitude = 0.55;
    mat2 rotation = mat2(0.82, -0.57, 0.57, 0.82);
    for (int i = 0; i < 6; i++) {
      value += noise(p) * amplitude;
      p = rotation * p * 2.03 + 9.17;
      amplitude *= 0.5;
    }
    return value;
  }
  void main() {
    vec2 drift = uWind * uTime;
    vec2 p = vUv * 4.2 + drift;
    float broad = fbm(p * 0.72);
    float detail = fbm(p * 2.1 + broad * 1.7);
    float field = broad * 0.72 + detail * 0.28;
    float threshold = mix(0.91, 0.43, uCoverage);
    float density = smoothstep(threshold, threshold + 0.16, field);
    density *= smoothstep(0.0, 0.10, vUv.x) * smoothstep(0.0, 0.10, vUv.y);
    density *= smoothstep(0.0, 0.10, 1.0 - vUv.x) * smoothstep(0.0, 0.10, 1.0 - vUv.y);
    float silver = smoothstep(threshold + 0.02, threshold + 0.19, fbm(p + vec2(-0.11, 0.08)));
    vec3 shadow = vec3(0.43, 0.49, 0.50);
    vec3 light = mix(vec3(0.88, 0.91, 0.90), uSunColor, 0.22);
    vec3 color = mix(shadow, light, 0.55 + silver * 0.45);
    if (uShadowMode > 0.5) {
      gl_FragColor = vec4(vec3(0.015, 0.025, 0.022), density * 0.34);
    } else {
      gl_FragColor = vec4(color, density * 0.76);
    }
  }
`,zx=31,Ax=`
  precision highp float;
  varying vec2 vUv;
  varying vec3 vWorldPosition;
  uniform float uTime;
  uniform float uMetresToScene;
  uniform vec2 uWind;
  uniform sampler2D uHydrologyMap;
  uniform sampler2D uFlowMap;
  #include <fog_pars_vertex>

  float vertexHash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
  }
  float vertexNoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(vertexHash(i), vertexHash(i + vec2(1.0, 0.0)), f.x),
               mix(vertexHash(i + vec2(0.0, 1.0)), vertexHash(i + vec2(1.0, 1.0)), f.x), f.y);
  }
  float vertexFbm(vec2 p) {
    float value = 0.0;
    float amplitude = 0.58;
    mat2 rotation = mat2(0.81, -0.59, 0.59, 0.81);
    for (int i = 0; i < 3; i++) {
      value += vertexNoise(p) * amplitude;
      p = rotation * p * 2.03 + vec2(5.7, -3.2);
      amplitude *= 0.47;
    }
    return value;
  }

  void main() {
    vUv = uv;
    vec4 hydrology = texture2D(uHydrologyMap, uv);
    float water = hydrology.r;
    float waterKind = hydrology.g;
    float flowStrength = hydrology.b;
    vec2 flowSample = texture2D(uFlowMap, uv).rg * 2.0 - 1.0;
    vec3 displaced = position;
    float ocean = smoothstep(0.72, 0.96, waterKind);
    float lake = smoothstep(0.26, 0.48, waterKind) * (1.0 - smoothstep(0.62, 0.82, waterKind));
    float river = 1.0 - smoothstep(0.18, 0.38, waterKind);
    vec2 wind = normalize(uWind + vec2(0.0001));
    vec2 flow = normalize(flowSample + vec2(0.0001));
    float oceanWave = (vertexFbm(displaced.xy * 6.5 + wind * uTime * 0.32) - 0.50) * 7.5;
    float lakeWave = (vertexFbm(displaced.xy * 13.0 + wind * uTime * 0.20 + vec2(9.0, 4.0)) - 0.50) * 0.42;
    vec2 channel = vec2(dot(displaced.xy, flow), dot(displaced.xy, vec2(-flow.y, flow.x)));
    float riverWave = (vertexFbm(channel * vec2(18.0, 38.0) + vec2(-uTime * (0.8 + flowStrength), 0.0)) - 0.50) * 0.16;
    displaced.z += water * uMetresToScene * (ocean * oceanWave + lake * lakeWave + river * riverWave);
    vec4 world = modelMatrix * vec4(displaced, 1.0);
    vWorldPosition = world.xyz;
    vec4 mvPosition = viewMatrix * world;
    gl_Position = projectionMatrix * mvPosition;
    #include <fog_vertex>
  }
`,Ex=`
  precision highp float;
  varying vec2 vUv;
  varying vec3 vWorldPosition;
  uniform float uTime;
  uniform vec2 uWind;
  uniform vec3 uSunDirection;
  uniform sampler2D uHydrologyMap;
  uniform sampler2D uFlowMap;
  #include <fog_pars_fragment>

  float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
  }
  float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
  }
  float fbm(vec2 p) {
    float value = 0.0;
    float amplitude = 0.54;
    mat2 rotation = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
      value += noise(p) * amplitude;
      p = rotation * p * 2.07 + vec2(7.3, -4.1);
      amplitude *= 0.48;
    }
    return value;
  }
  float warpedSurface(vec2 p) {
    vec2 warp = vec2(fbm(p * 0.37 + vec2(11.2, -3.7)), fbm(p * 0.37 + vec2(-8.4, 6.1)));
    vec2 domain = p + (warp - 0.5) * 2.4;
    return fbm(domain) * 0.72 + fbm(domain * 2.73 + vec2(19.0, -13.0)) * 0.28;
  }
  float waterSurface(vec2 uv, float kind, vec2 wind, vec2 flow, float strength) {
    if (kind > 0.72) {
      return warpedSurface(uv * 22.0 + wind * uTime * 0.085);
    }
    if (kind > 0.24) {
      return warpedSurface(uv * 31.0 + wind * uTime * 0.045 + vec2(17.0, 9.0));
    }
    vec2 across = vec2(-flow.y, flow.x);
    vec2 channel = vec2(dot(uv, flow), dot(uv, across));
    return warpedSurface(channel * vec2(48.0, 96.0) + vec2(-uTime * (0.22 + strength * 0.34), 0.0));
  }

  void main() {
    vec4 hydrology = texture2D(uHydrologyMap, vUv);
    float water = hydrology.r;
    float waterKind = hydrology.g;
    float flowStrength = hydrology.b;
    vec2 flowSample = texture2D(uFlowMap, vUv).rg * 2.0 - 1.0;
    if (water < 0.16) discard;
    float ocean = smoothstep(0.72, 0.96, waterKind);
    float lake = smoothstep(0.26, 0.48, waterKind) * (1.0 - smoothstep(0.62, 0.82, waterKind));
    float river = 1.0 - smoothstep(0.18, 0.38, waterKind);
    vec2 wind = normalize(uWind + vec2(0.0001));
    vec2 flow = normalize(flowSample + vec2(0.0001));
    float footprint = max(length(fwidth(vUv)) * 1.5, 0.0012);
    float centre = waterSurface(vUv, waterKind, wind, flow, flowStrength);
    float sampleX = waterSurface(vUv + vec2(footprint, 0.0), waterKind, wind, flow, flowStrength);
    float sampleY = waterSurface(vUv + vec2(0.0, footprint), waterKind, wind, flow, flowStrength);
    float normalStrength = ocean * 0.00165 + lake * 0.0012 + river * (0.0009 + flowStrength * 0.0011);
    vec2 gradient = vec2(sampleX - centre, sampleY - centre) / footprint * normalStrength;
    vec3 normal = normalize(vec3(-gradient.x, 1.0, -gradient.y));
    vec3 viewDirection = isOrthographic ? vec3(0.0, 1.0, 0.0) : normalize(cameraPosition - vWorldPosition);
    // Water is a dark body under a mirror: what it shows is the sky in the
    // mirrored direction, more of it the more grazing the view (Fresnel), plus
    // the sun's glitter path. The sky comes from the same atmosphere as the dome.
    float facing = max(dot(normal, viewDirection), 0.0);
    float fresnel = 0.02 + 0.98 * pow(1.0 - facing, 5.0);
    vec3 mirrored = reflect(-viewDirection, normal);
    mirrored.y = abs(mirrored.y) + 0.02;
    #if defined( USE_FOG ) && ! defined( FOG_EXP2 )
      vec3 skyMirror = atmSky(normalize(mirrored), max(cameraPosition.y * fogNear, 2.0), fogFar);
      vec3 sunTint = atmSunTransmittance(fogFar);
    #else
      vec3 skyMirror = vec3(0.39, 0.53, 0.56);
      vec3 sunTint = vec3(1.0, 0.91, 0.72);
    #endif
    vec3 reflectedSun = reflect(-normalize(uSunDirection), normal);
    float sunFacing = max(dot(reflectedSun, viewDirection), 0.0);
    // Unresolved ripples spread the sun's image into a path; the far, grazing
    // part of it is the brightest thing in a landscape.
    float glitter = pow(sunFacing, 90.0) * 0.35 + pow(sunFacing, 900.0) * 6.0;
    vec3 body = vec3(0.018, 0.105, 0.135) * ocean
      + vec3(0.035, 0.145, 0.155) * lake
      + vec3(0.075, 0.175, 0.155) * river;
    vec3 base = body * (1.0 - fresnel) + skyMirror * fresnel * 0.92 + sunTint * glitter * (0.3 + 0.7 * fresnel);
    float edgeFoam = smoothstep(0.16, 0.42, water) * (1.0 - smoothstep(0.42, 0.72, water));
    float streamFoam = river * flowStrength * smoothstep(0.73, 0.92, centre);
    base = mix(base, vec3(0.72, 0.79, 0.75), edgeFoam * ocean * 0.38 + streamFoam * 0.14);
    float alpha = mix(mix(0.52, 0.86, river * smoothstep(0.2, 0.5, water)), 0.82, ocean) * smoothstep(0.12, 0.58, water);
    alpha = max(alpha, river * 0.9 * smoothstep(0.16, 0.42, water));
    gl_FragColor = vec4(base, alpha);
    #include <fog_fragment>
  }
`;function Rx({result:o,config:l,cameraMode:r,cityFocus:c,cityScene:s,onNeedCity:f,shot:h,onShotReady:v}){const m=dt.useRef(null),d=dt.useRef(null),x=dt.useRef(s??null);x.current=s??null;const b=dt.useRef(f);b.current=f,dt.useEffect(()=>{d.current?.(s??null)},[s]);const T=dt.useRef(c);T.current=c;const A=dt.useRef(h);A.current=h;const R=dt.useRef(v);R.current=v;const[L,S]=dt.useState(null),j=P=>{const k=new fp,_=Ve.degToRad(l.sunAzimuth),$=Ve.degToRad(Ve.clamp(l.sunElevation,3,85)),Z=new ot(Math.sin(_)*Math.cos($),Math.sin($),Math.cos(_)*Math.cos($)).normalize(),le=g=>{const y=Math.sin(g),M=1/(y+.50572*Math.pow(96.07995-Ve.radToDeg(Math.acos(y)),-1.6364)),z=Hh(l.haze);return[58e-7,135e-7,331e-7].map(O=>Math.exp(-(O*8e3+z*1300)*M))},W=le($),J=le(Ve.degToRad(zx)),ye=W.map((g,y)=>g/J[y]),Me=Math.max(...ye);rx(Z),k.fog=cx(o.worldSizeKm*1e3/3.2,l.haze);const G=r==="satellite"?new xh(-1.7,1.7,1.7,-1.7,5e-6,30):new Jo(42,1,5e-6,30);r==="satellite"?(G.position.set(0,5.2,.001),G.up.set(0,0,-1)):G.position.set(3.15,1.65,3.15);const N=new zg({antialias:!ea,powerPreference:"high-performance"});N.setPixelRatio(ea?1:Math.min(window.devicePixelRatio,2)),N.outputColorSpace=yo,N.toneMapping=up,N.shadowMap.enabled=!Ls,N.shadowMap.type=Ag,N.shadowMap.autoUpdate=!1,N.toneMappingExposure=1.08,P.appendChild(N.domElement);const se=N.capabilities;if(!se.isWebGL2)throw new Error("此浏览器没有 WebGL2，无法绘制 3D 地形。");if(o.meshSize>se.maxTextureSize)throw new Error(`此设备的最大纹理尺寸为 ${se.maxTextureSize}，低于网格 ${o.meshSize}；请选择更小的网格。`);const ne=N.extensions.has("EXT_color_buffer_float")||N.extensions.has("EXT_color_buffer_half_float"),U=ea||Ls;N.domElement.addEventListener("webglcontextlost",g=>{g.preventDefault(),console.error("[webgl] context lost")}),N.domElement.addEventListener("webglcontextrestored",()=>console.warn("[webgl] context restored"));const K=i2(N);let B=null;const ee=!U&&ne&&new URLSearchParams(window.location.search).get("probe")!=="0"?mx(N,k):null,{material:be,uniforms:C}=hx(Z,l.haze,l.cloudCoverage/100),Q=new mt(new js(9e3,48,28),be);Q.frustumCulled=!1,Q.renderOrder=-100,k.add(Q);try{if(!ne&&U)throw new Error("no half-float render targets");C.uAmbientBake.value=1,k.environment=sx(N,be),C.uAmbientBake.value=0,B=k.environment}catch(g){console.warn("[terrain3d] sky environment skipped",g),k.environment=null}k.environmentIntensity=1,N.toneMappingExposure=r==="satellite"?1.05:1.3;const me=new x1(13950704,.1);me.position.set(.5,.4,.6),k.add(me);let F=null,pe=null,ve=null;const Ee=[],ke=new URLSearchParams(window.location.search).get("ao")==="0";try{if(ea||!ne||new URLSearchParams(window.location.search).get("post")==="0")throw new Error("post disabled for diagnosis");const g=new Fs(2,2,{type:il,samples:4}),y=new o3(N,g);y.setPixelRatio(N.getPixelRatio());const M=new u3(k,G),z=new xo(k,G,P.clientWidth||2,P.clientHeight||2);d3(z),z.output=xo.OUTPUT.Default,z.blendIntensity=.85;const O=3.2/(o.worldSizeKm*1e3);z.updateGtaoMaterial({radius:.8*O,distanceExponent:1.1,thickness:1.4*O,scale:1,samples:16}),z.updatePdMaterial({lumaPhi:10,depthPhi:2,normalPhi:3,radius:4,rings:2,samples:8}),m3(z.normalMaterial),Pc(z.normalMaterial,"normal");{const D=z,H=D._renderOverride.bind(z);D._renderOverride=(...Y)=>{const te=Ee.map(ie=>ie.visible);for(const ie of Ee)ie.visible=!1;H(...Y),Ee.forEach((ie,fe)=>{ie.visible=te[fe]})}}const q=new Lr(new Zt(960,540),.2,.6,1.05);y.addPass(M),y.addPass(z),y.addPass(h3()),y.addPass(q),y.addPass(new c3),new URLSearchParams(window.location.search).get("lens")!=="0"&&(ve=dx(),y.addPass(ve.pass)),y.setSize(P.clientWidth||2,P.clientHeight||2),F=y,pe=z}catch{F=null,pe=null}const ue=new Eg(G,N.domElement);ue.enableDamping=!0,ue.dampingFactor=.065,ue.zoomToCursor=!0,ue.screenSpacePanning=!0,ue.target.set(0,.055,0),r==="satellite"?(ue.enableRotate=!1,ue.enablePan=!0,ue.minZoom=.75,ue.maxZoom=131072):(ue.minDistance=8e-5,ue.maxDistance=7.5,ue.maxPolarAngle=Math.PI*.495);const Ke=Ni(lp(o.heightDataBase64),o.meshSize),I=new Vc(3.2,3.2,o.meshSize-1,o.meshSize-1),De=I.attributes.position;{const g=I.attributes.uv,y=o.meshSize,M=z=>Math.min(y-3,Math.max(2,z));for(let z=0;z<y;z+=1)for(let O=0;O<y;O+=1)O>=2&&O<y-2&&z>=2&&z<y-2||g.setXY(z*y+O,M(O)/(y-1),1-M(z)/(y-1))}const E=3.2/(o.worldSizeKm*1e3),Pe=1/E,Je=1.6,tt=3.2/Math.max(2,o.meshSize-1)*.5,Ct=1.7*E,Ft=.35*E;G instanceof Jo&&(ue.minDistance=1.2*E,ue.maxDistance=Math.max(7.5,o.worldSizeKm*1e3*E*2.4));const It=o.citySites??[];for(let g=0;g<Ke.length;g+=1){const y=Math.max(0,Ke[g]-o.stats.minElevation);De.setZ(g,y*E)}De.needsUpdate=!0,I.computeVertexNormals();const ia=new Rg().load(o.previewDataUrl);ia.colorSpace=yo,ia.anisotropy=Math.min(U?4:16,N.capabilities.getMaxAnisotropy());const na=new Xe({map:ia,roughness:.96,metalness:0}),hn=new Uint16Array(Ke.length);let Na=1;for(let g=0;g<Ke.length;g+=1){const y=Math.max(0,Ke[g]-o.stats.minElevation);Na=Math.max(Na,y),hn[g]=Ng.toHalfFloat(y)}const Et=new ha(hn,o.meshSize,o.meshSize,w1,il);Et.minFilter=sa,Et.magFilter=sa,Et.wrapS=Et.wrapT=Ei,Et.generateMipmaps=!1,Et.needsUpdate=!0;const wo=Ni(o.materialDataBase64?Wl(o.materialDataBase64):new Uint8Array(o.meshSize*o.meshSize*4),o.meshSize,4,5),ra=new ha(wo,o.meshSize,o.meshSize,Qn,wh);ra.minFilter=sa,ra.magFilter=sa,ra.wrapS=ra.wrapT=Ei,ra.generateMipmaps=!1,ra.needsUpdate=!0;const Da=new ha(Wl(o.cultivatedDataBase64),o.meshSize,o.meshSize,w1,wh);Da.minFilter=sa,Da.magFilter=sa,Da.wrapS=Da.wrapT=Ei,Da.generateMipmaps=!1,Da.needsUpdate=!0;const Wa=Ve.degToRad(l.windDirection),dn={uMaterialTex:{value:ra},uDetailSeed:{value:l.seed>>>0},uFarmTex:{value:Da},uWindDir:{value:new Zt(Math.cos(Wa),Math.sin(Wa))},uHeightTex:{value:Et},uHeightN:{value:o.meshSize},uM2S:{value:E},uMaxHeightScene:{value:Na*E},uSunWorld:{value:Z.clone()},uSunViewDir:{value:Z.clone()}};na.onBeforeCompile=g=>{g.uniforms.uMetres={value:Pe},Object.assign(g.uniforms,dn),g.vertexShader=g.vertexShader.replace("#include <common>",`#include <common>
varying vec3 vDetailP;`).replace("#include <begin_vertex>",`#include <begin_vertex>
vDetailP = (modelMatrix * vec4(position, 1.0)).xyz;`);const y="RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );",M=vu.lights_fragment_begin,z=M.lastIndexOf(y),O=z<0?M:M.slice(0,z)+`directLight.color *= mix(1.0, gSunLit, step(0.98, dot(directionalLight.direction, uSunViewDir)));
		`+M.slice(z);g.fragmentShader=g.fragmentShader.replace("#include <lights_fragment_begin>",O).replace("#include <common>",`#include <common>
varying vec3 vDetailP;
uniform float uMetres;
// Integer lattice hashing avoids losing the fractional hash at kilometre scales.
uniform highp uint uDetailSeed;
float dHash(vec2 p) {
  uvec2 cell = uvec2(ivec2(p));
  uint h = (cell.x * 0x8da6b343u + cell.y * 0xd8163841u) ^ uDetailSeed;
  h ^= h >> 16u;
  h *= 0x7feb352du;
  h ^= h >> 15u;
  h *= 0x846ca68bu;
  return float((h ^ (h >> 16u)) >> 8u) / 16777216.0;
}
float dNoise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(dHash(i), dHash(i + vec2(1, 0)), f.x), mix(dHash(i + vec2(0, 1)), dHash(i + vec2(1, 1)), f.x), f.y);
}
float dFbm(vec2 p) {
  mat2 turn = mat2(0.8, 0.6, -0.6, 0.8);
  vec2 q = turn * p;
  return 0.5 * dNoise(p) + 0.3 * dNoise(q * 2.13 + 7.1) + 0.2 * dNoise(turn * q * 4.37 + 3.7);
}
uniform sampler2D uFarmTex;
${bx}
// ---- eroded relief -------------------------------------------------------
// The mesh is one sample per ~150 m, so every ridge, gully and spur finer than
// that has to be synthesised. Gradient noise with analytic derivatives, folded
// into ridges, with each octave damped by the slope the previous ones built:
// flat ground between steep flanks stays smooth and the flanks themselves break
// into branching gullies, which is what water does and plain fbm does not.
vec2 eHash(vec2 p) {
  return vec2(dHash(p), dHash(p + vec2(317, -173))) * 2.0 - 1.0;
}
vec3 eNoise(vec2 x) {
  vec2 i = floor(x), f = fract(x);
  vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  vec2 du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  vec2 ga = eHash(i), gb = eHash(i + vec2(1.0, 0.0)), gc = eHash(i + vec2(0.0, 1.0)), gd = eHash(i + vec2(1.0, 1.0));
  float va = dot(ga, f), vb = dot(gb, f - vec2(1.0, 0.0)), vc = dot(gc, f - vec2(0.0, 1.0)), vd = dot(gd, f - vec2(1.0, 1.0));
  float k = va - vb - vc + vd;
  float v = va + u.x * (vb - va) + u.y * (vc - va) + u.x * u.y * k;
  vec2 d = ga + u.x * (gb - ga) + u.y * (gc - ga) + u.x * u.y * (ga - gb - gc + gd) + du * (u.yx * k + vec2(vb - va, vc - va));
  return vec3(v, d);
}
// x: relief height 0..1 (ridges high, gully floors low), yz: d(height in metres)/d(metre).
float gErodeH;
vec2 gErodeG;
uniform sampler2D uHeightTex;
uniform sampler2D uMaterialTex;
uniform vec2 uWindDir;
float gSnow = 0.0;
uniform float uHeightN;
uniform float uM2S;
uniform float uMaxHeightScene;
uniform vec3 uSunWorld;
uniform vec3 uSunViewDir;
float gSunLit = 1.0;
// Height (scene units) of the terrain at scene x/z, bilinear.
float terrainHeightScene(vec2 xz) {
  vec2 uv = ((xz + 1.6) / 3.2 * (uHeightN - 1.0) + 0.5) / uHeightN;
  return texture2D(uHeightTex, uv).r * uM2S;
}
// Wind-sculpted snow surface in metres: long drifts stretched along the wind,
// and finer ripples (sastrugi) that fade out with the pixel footprint.
float snowSurface(vec2 p, float foot) {
  vec2 w = uWindDir;
  vec2 pw = vec2(-w.y, w.x);
  vec2 q = vec2(dot(p, w) / 300.0, dot(p, pw) / 75.0);
  float drifts = dFbm(q) * 9.0 + dFbm(q * 3.3 + 5.0) * 2.4;
  float ripples = dNoise(vec2(dot(p, w) / 14.0, dot(p, pw) / 3.2) + 9.0) * 0.28 * (1.0 - smoothstep(0.8, 5.0, foot));
  return drifts + ripples;
}
// Soft cast shadow: march toward the sun and track how close the ray comes to
// the ground relative to how far it has travelled (a penumbra proportional to
// distance, as a real sun disc gives).
float sunVisibility(vec3 P) {
  float lit = 1.0;
  float stepM = 30.0;
  float t = 60.0;
  for (int i = 0; i < 36; i++) {
    vec3 q = P + uSunWorld * (t * uM2S);
    if (q.y > uMaxHeightScene || abs(q.x) > 1.6 || abs(q.z) > 1.6) break;
    // The mesh interpolates triangles while the texture interpolates bilinearly;
    // on a sharp crest they differ by tens of metres, so give the ray that much
    // slack or the ridge line shadows itself in dots.
    float clearance = q.y - terrainHeightScene(q.xz) + 14.0 * uM2S;
    lit = min(lit, clamp(clearance / (0.10 * t * uM2S) + 0.25, 0.0, 1.0));
    if (lit <= 0.0) break;
    t += stepM;
    stepM *= 1.13;
  }
  return lit * lit * (3.0 - 2.0 * lit);
}
void erodedRelief(vec2 p, float footprint, float amplitude) {
  float a = 0.0, b = 1.0, norm = 0.0;
  vec2 d = vec2(0.0), g = vec2(0.0);
  float f = 1.0 / 2400.0;
  mat2 m = mat2(0.8, -0.6, 0.6, 0.8);
  mat2 R = mat2(1.0, 0.0, 0.0, 1.0);
  vec2 q = p * f;
  for (int i = 0; i < 9; i++) {
    float lambda = 1.0 / f;
    float w = 1.0 - smoothstep(lambda * 0.08, lambda * 0.30, footprint);
    vec3 n = eNoise(q);
    float r = 1.0 - abs(n.x);
    vec2 dr = -sign(n.x) * n.yz;
    d += dr * 0.5;
    float damp = 1.0 / (1.0 + dot(d, d));
    a += b * w * r * damp;
    g += (transpose(R) * dr) * (b * w * f * damp);
    norm += b * damp;
    b *= 0.46;
    q = m * q * 2.0 + 17.3;
    R = m * R;
    f *= 2.0;
  }
  gErodeH = clamp(a / max(norm, 1e-4), 0.0, 1.0);
  gErodeG = g * amplitude;
}`).replace("#include <map_fragment>",`#include <map_fragment>
{
  vec2 pm = vDetailP.xz * uMetres;
  float dm = length(vDetailP - cameraPosition) * uMetres;
  float w0 = 1.0 - smoothstep(6.0, 60.0, dm);
  float w1 = 1.0 - smoothstep(40.0, 320.0, dm);
  float w2 = 1.0 - smoothstep(250.0, 1800.0, dm);
  float w3 = 1.0 - smoothstep(1500.0, 12000.0, dm);
  float grain = dFbm(pm * 9.0) - 0.5;
  float tufts = dFbm(pm * 1.9) - 0.5;
  float blotch = dFbm(pm * 0.21) - 0.5;
  float region = dFbm(pm * 0.021) - 0.5;
  float tone = 1.0 + w0 * grain * 0.7 + w1 * tufts * 0.55 + w2 * blotch * 0.45 + w3 * region * 0.3;
  diffuseColor.rgb *= tone;
  // Warm the dry patches and cool the lush ones a little, as real fields do.
  diffuseColor.rgb += (w1 * tufts + w2 * blotch) * vec3(0.045, 0.03, -0.02);
  float blades = dNoise(vec2(pm.x * 38.0 + pm.y * 11.0, pm.y * 70.0)) * dNoise(pm * 23.0 + 9.0);
  diffuseColor.rgb *= 1.0 + w0 * (blades - 0.25) * 0.9;
  // Vegetated ground only (roads, water and city surfaces are baked into the
  // same texture and must not get grass grain or soil): greenness gate.
  float veg = smoothstep(-0.01, 0.05, diffuseColor.g - max(diffuseColor.r, diffuseColor.b));
  // Meadow clumps: dark hollows between tufts and pale dry stalks, at a scale that
  // survives out to a few hundred metres (the blade streaks above do not).
  float clump = dNoise(pm * 3.3) * 0.6 + dNoise(pm * 8.9 + 3.0) * 0.4;
  diffuseColor.rgb *= 1.0 + veg * w1 * (clump - 0.5) * 0.55;
  diffuseColor.rgb += veg * w1 * smoothstep(0.62, 0.86, clump) * vec3(0.06, 0.05, -0.01);
  // Bare soil in scuffs and worn patches, dry straw in broad drifts: without
  // them a field is one green from horizon to boots.
  float soilShape = dFbm(pm * 0.17 + 13.0) + 0.25 * dNoise(pm * 1.3);
  float soil = smoothstep(0.735, 0.80, soilShape) * veg * (1.0 - smoothstep(600.0, 3500.0, dm));
  vec3 soilColour = vec3(0.27, 0.19, 0.12) * (0.75 + 0.5 * dNoise(pm * 7.0 + 2.0));
  diffuseColor.rgb = mix(diffuseColor.rgb, soilColour, soil * 0.72);
  float straw = smoothstep(0.52, 0.74, dFbm(pm * 0.0125 + 5.0)) * veg;
  diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * vec3(1.32, 1.14, 0.62) + vec3(0.03, 0.02, 0.0), straw * (1.0 - smoothstep(3000.0, 14000.0, dm)) * 0.55);
  // Dark, wetter hollows where the ground gathers water.
  float wet = smoothstep(0.62, 0.80, dFbm(pm * 0.045 + 31.0)) * veg;
  diffuseColor.rgb *= 1.0 - wet * 0.22 * (1.0 - smoothstep(800.0, 6000.0, dm));
  // Eroded relief. Its strength follows the slope the mesh already has, so flat
  // ground stays flat and steep ground breaks into spurs and gullies. The height
  // and gradient are kept for the normal pass below.
  {
    vec3 wn = normalize(inverseTransformDirection(normalize(vNormal), viewMatrix));
    float slope = 1.0 - clamp(wn.y, 0.0, 1.0);
    float steep = smoothstep(0.06, 0.42, slope);
    erodedRelief(pm, dm * 0.0016, 380.0 * (0.12 + 1.9 * steep));
    float hn = smoothstep(0.18, 0.82, gErodeH);
    // ---- natural ground, built from cover and relief ----------------------
    // Colour is decided per pixel by what the ground is doing, not read from a
    // 78 m image: steep ground is bare rock banded by strata and cut by cracks,
    // scree gathers below it, soil and grass sit on the gentle ground, forest
    // follows the gully floors, and snow lies on benches and in gullies while
    // wind scours the ridges. The baked image supplies only the rock tint (the
    // lithology colour) and everything that is not natural: water, roads, fields.
    vec2 muv = ((vDetailP.xz + 1.6) / 3.2 * (uHeightN - 1.0) + 0.5) / uHeightN;
    vec4 ctrl = texture2D(uMaterialTex, muv);
    // Evaluate derivatives before non-uniform cover branches at shorelines.
    float altM = vDetailP.y * uMetres;
    float altStep = fwidth(altM);
    float pixelM = max(length(dFdx(pm)), length(dFdy(pm)));
    if (ctrl.a > 0.004) {
      vec3 nf = normalize(wn + vec3(-gErodeG.x, 0.0, -gErodeG.y));
      float sf = 1.0 - clamp(nf.y, 0.0, 1.0);
      float foot = max(pixelM, dm * 0.0016);
      float bl = max(dot(diffuseColor.rgb, vec3(0.299, 0.587, 0.114)), 0.05);
      vec3 tint = mix(vec3(1.0), diffuseColor.rgb / bl, 0.7);
      // Detail fades with the pixel footprint so far ground averages, not shimmers.
      float a1 = 1.0 - smoothstep(0.4, 1.6, foot);
      float a2 = 1.0 - smoothstep(2.0, 9.0, foot);
      float a3 = 1.0 - smoothstep(10.0, 45.0, foot);
      float warpS = dFbm(pm / 180.0);
      // A band is only drawn while a pixel spans well under its thickness; on a
      // cliff altitude changes fast across a pixel, so judge it by that, not by
      // distance, or the bands alias into stripes.

      float bandA = 1.0 - smoothstep(38.0 * 0.06, 38.0 * 0.28, altStep);
      float bandB = 1.0 - smoothstep(7.5 * 0.06, 7.5 * 0.28, altStep);
      // Beds of uneven thickness, dipping a few degrees and gently folded: evenly
      // spaced level bands read as scan lines, not as rock.
      float bedM = altM + dot(pm, vec2(0.052, 0.031)) + 60.0 * warpS;
      float strata = mix(0.5, dNoise(vec2(bedM / 30.0, 0.37)), bandA);
      float strataF = mix(0.5, dNoise(vec2(bedM / 5.0 + 3.0 * dFbm(pm / 40.0), 7.1)), bandB);
      float cr = abs(dNoise(pm / 7.0) - 0.5);
      float cracks = (1.0 - smoothstep(0.0, 0.05, cr)) * a1;
      float rockLum = 0.115 + 0.075 * strata * (0.4 + 0.6 * a3) + 0.040 * strataF * a2
        + 0.05 * (dFbm(pm / 23.0) - 0.5) * a2 + 0.05 * (dFbm(pm / 310.0) - 0.5);
      rockLum *= (1.0 - 0.45 * cracks) * (0.86 + 0.28 * hn);
      vec3 rock = tint * rockLum;
      vec3 soil = tint * 0.105 * (0.88 + 0.24 * dNoise(pm / 5.0) * a2 + 0.12 * (dFbm(pm / 90.0) - 0.5));
      vec3 scree = mix(rock, soil, 0.45) * (0.92 + 0.22 * dNoise(pm / 1.7) * a1);
      vec3 grass = vec3(0.075, 0.098, 0.034) * (0.72 + 0.55 * dFbm(pm / 36.0)) * (0.9 + 0.2 * dNoise(pm / 2.3) * a1);
      vec3 forest = vec3(0.028, 0.052, 0.024) * (0.62 + 0.75 * dNoise(pm / 9.0) * a2 + 0.3 * dFbm(pm / 260.0));
      // Old snow is grey-white, not paper: packed drifts, wind crust and a little
      // dust, in a cool tint that sky light turns bluer in shade.
      float packed = dFbm(vec2(dot(pm, uWindDir) / 420.0, dot(pm, vec2(-uWindDir.y, uWindDir.x)) / 90.0));
      float streak = dNoise(vec2(dot(pm, uWindDir) / 40.0, dot(pm, vec2(-uWindDir.y, uWindDir.x)) / 5.5)) * a2;
      vec3 snow = vec3(0.60, 0.635, 0.69) * (0.72 + 0.42 * packed + 0.10 * streak);

      // The gully pattern only means anything where the ground is sloped; on a
      // bench or a plateau it would imprint noise blotches on snow and grass.
      float hnm = mix(0.5, hn, smoothstep(0.03, 0.20, sf));
      float vegLimit = 1.0 - smoothstep(0.10, 0.24, sf);
      float rockW = smoothstep(0.15, 0.40, sf);
      float forestW = ctrl.r * vegLimit * mix(0.5, 1.0, 1.0 - hnm);
      float grassW = ctrl.g * vegLimit * mix(0.7, 1.0, 1.0 - hnm);
      float screeW = smoothstep(0.08, 0.15, sf) * (1.0 - smoothstep(0.24, 0.36, sf)) * (1.0 - 0.5 * hn) * (1.0 - ctrl.r);
      // Snow is a layer of varying depth, not a tint: it thins over ridges and
      // steep ground until rock shows through, in ragged islands and tongues.
      // From far enough that a pixel spans the patches, the snow line is an
      // average, not a scatter of white pixels.
      float a4 = 1.0 - smoothstep(25.0, 110.0, foot);
      float depthNoise = mix(dFbm(pm / 520.0), dFbm(pm / 130.0), a4) * 0.8 + dFbm(pm / 17.0) * 0.25 * a2;
      float depth = ctrl.b * (0.55 + depthNoise) + 0.30 * (1.0 - hnm) - 0.30;
      float snowW = smoothstep(0.26, 0.40, depth) * (1.0 - smoothstep(0.20, 0.46, sf));
      // Sheltered gullies retain moisture. Exposed, sparsely wooded slopes
      // carry dry grass, with broad patches visible beyond the tuft scale.
      float exposure = dot(nf.xz, normalize(vec2(0.4, 0.9)));
      float dry = smoothstep(0.36, 0.76, warpS + 0.22 * exposure
        + 0.32 * (hnm - 0.5) - 0.25 * ctrl.r + 0.16 * region * a3);
      grass = mix(grass, vec3(0.176, 0.139, 0.064) * (0.9 + 0.2 * warpS), dry * 0.78);
      forest *= mix(vec3(0.83, 0.95, 0.94), vec3(1.34, 1.10, 0.89), dry);
      soil *= 0.82 + 0.36 * dry;
      vec3 c = soil;
      c = mix(c, grass, grassW * (1.0 - rockW));
      c = mix(c, forest, forestW * (1.0 - rockW));
      c = mix(c, scree, screeW * 0.6);
      c = mix(c, rock, rockW);
      c = mix(c, snow, clamp(snowW, 0.0, 1.0));
      gSnow = clamp(snowW, 0.0, 1.0) * ctrl.a;
      diffuseColor.rgb = mix(diffuseColor.rgb, c, ctrl.a);
    }
    // Farmland: the field grid in place of the baked image's blotches, which
    // at one texel per 40 m are only patches of colour.
    float farm = smoothstep(0.07, 0.30, texture2D(uFarmTex, muv).r) * (1.0 - ctrl.a);
    if (farm > 0.004) {
      float footF = max(pixelM, 0.02);
      vec3 fc = farmColour(pm, footF);
      diffuseColor.rgb = mix(diffuseColor.rgb, fc * (0.94 + 0.12 * hn), farm);
    }
    // Contact shadow in gully floors and on the lee of spurs.
    diffuseColor.rgb *= mix(1.0, 0.55 + 0.65 * hn, 0.20 + 0.40 * steep);
    gSunLit = sunVisibility(vDetailP);
  }
}`).replace("#include <normal_fragment_maps>",`#include <normal_fragment_maps>
{
  vec2 pb = vDetailP.xz * uMetres;
  float db = length(vDetailP - cameraPosition) * uMetres;
  float wb = 1.0 - smoothstep(4.0, 90.0, db);
  if (wb > 0.001) {
    float e = 0.02;
    float h0 = dFbm(pb * 14.0) + 0.6 * dNoise(pb * 45.0);
    float hx = dFbm((pb + vec2(e, 0.0)) * 14.0) + 0.6 * dNoise((pb + vec2(e, 0.0)) * 45.0);
    float hz = dFbm((pb + vec2(0.0, e)) * 14.0) + 0.6 * dNoise((pb + vec2(0.0, e)) * 45.0);
    vec3 g = mat3(viewMatrix) * vec3(-(hx - h0) / e, 0.0, -(hz - h0) / e) * 0.035 * wb;
    normal = normalize(normal + g);
  }
  // Mid- and macro-relief: hummocks a few metres across out to the middle
  // distance, and long swells beyond, tilted in world space like the crumb
  // relief above. Low sun on these is what stops distant ground from reading as
  // a lit flat sheet; both fade out only where the mesh's own relief takes over.
  float wmid = 1.0 - smoothstep(30.0, 1600.0, db);
  float wmac = 1.0 - smoothstep(400.0, 9000.0, db);
  if (wmid > 0.001 || wmac > 0.001) {
    float em = 0.6;
    float m0 = dFbm(pb * 0.31) + 0.5 * dNoise(pb * 0.9 + 4.0);
    float mx = dFbm((pb + vec2(em, 0.0)) * 0.31) + 0.5 * dNoise((pb + vec2(em, 0.0)) * 0.9 + 4.0);
    float mz = dFbm((pb + vec2(0.0, em)) * 0.31) + 0.5 * dNoise((pb + vec2(0.0, em)) * 0.9 + 4.0);
    float eM = 12.0;
    float b0 = dFbm(pb * 0.021 + 17.0);
    float bx = dFbm((pb + vec2(eM, 0.0)) * 0.021 + 17.0);
    float bz = dFbm((pb + vec2(0.0, eM)) * 0.021 + 17.0);
    vec3 gm = mat3(viewMatrix) * vec3(-(mx - m0) / em * 0.20 * wmid - (bx - b0) / eM * 2.6 * wmac, 0.0, -(mz - m0) / em * 0.20 * wmid - (bz - b0) / eM * 2.6 * wmac);
    normal = normalize(normal + gm);
  }
  normal = normalize(normal + mat3(viewMatrix) * vec3(-gErodeG.x, 0.0, -gErodeG.y));
  if (gSnow > 0.01) {
    vec2 ps = vDetailP.xz * uMetres;
    float fs = length(vDetailP - cameraPosition) * uMetres * 0.0016;
    float es = max(1.5, fs * 1.2);
    float s0 = snowSurface(ps, fs);
    float sx = snowSurface(ps + vec2(es, 0.0), fs);
    float sz = snowSurface(ps + vec2(0.0, es), fs);
    normal = normalize(normal + mat3(viewMatrix) * vec3(-(sx - s0) / es, 0.0, -(sz - s0) / es) * gSnow);
  }
}`)};const ka=new mt(I,na);ka.renderOrder=Ep,ka.rotation.x=-Math.PI/2,k.add(ka);const mn=Wl(o.forestDataBase64),Ja=Wl(o.vegetationExclusionDataBase64),pn=Ls?0:ea?12e3:45e3,oa=ph(o.farTrees,2,E),vn=oa.material,da=[],bo=[],Mo=[],ft=(g,y,M)=>{const z=Math.sin(g*127.1+y*311.7+M*74.7+l.seed*.013)*43758.5453;return z-Math.floor(z)};for(let g=1;g+1<o.meshSize;g+=1)for(let y=1;y+1<o.meshSize;y+=1){const M=g*o.meshSize+y,z=mn[M]/255;if(Ja[M]>32||z<.38||ft(y,g,1)>z*.62||da.length>=pn)continue;const O=(ft(y,g,2)-.5)*.86,q=(ft(y,g,3)-.5)*.86,D=-1.6+(y+O)/(o.meshSize-1)*3.2,H=-1.6+(g+q)/(o.meshSize-1)*3.2,Y=.68+ft(y,g,4)*.72,te=new In;te.compose(new ot(D,Math.max(0,Ke[M]-o.stats.minElevation)*E,H),new cu().setFromAxisAngle(new ot(0,1,0),ft(y,g,5)*Math.PI*2),new ot(.75+ft(y,g,6)*.55,Y,.75+ft(y,g,7)*.55)),da.push(te);const ie=.8+ft(y,g,9)*.36;bo.push(new Lt(ie*(1+(ft(y,g,8)-.5)*.1),ie,ie*(1-(ft(y,g,8)-.5)*.1))),Mo.push(Math.floor(ft(y,g,10)*oa.geometries.length)%oa.geometries.length)}const Ua=new Aa;oa.geometries.forEach((g,y)=>{const M=[];if(Mo.forEach((O,q)=>{O===y&&M.push(q)}),!M.length)return;const z=new Pa(g,vn,M.length);M.forEach((O,q)=>{z.setMatrixAt(q,da[O]),z.setColorAt(q,bo[O])}),z.instanceMatrix.needsUpdate=!0,z.instanceColor&&(z.instanceColor.needsUpdate=!0),Ua.add(z)}),k.add(Ua),Ee.push(Ua);const Xa=Ls?0:ea?6e3:32e3,rl=[ph(o.farTrees,0,E),ph(o.farTrees,1,E)],So=rl[1].material;rl[0].material.dispose();const Gs=rl.map(g=>g.geometries.map(y=>{const M=new Pa(y,So,Xa);return M.instanceMatrix.setUsage(ru),M.count=0,k.add(M),M})),cl=Gs.flat();Ee.push(...cl);const En=(g,y,M)=>{const z=Ve.clamp((y+1.6)/3.2*(o.meshSize-1),0,o.meshSize-1),O=Ve.clamp((M+1.6)/3.2*(o.meshSize-1),0,o.meshSize-1),q=Math.floor(z),D=Math.floor(O),H=Math.min(o.meshSize-1,q+1),Y=Math.min(o.meshSize-1,D+1),te=z-q,ie=O-D,fe=Ve.lerp(g[D*o.meshSize+q],g[D*o.meshSize+H],te),xe=Ve.lerp(g[Y*o.meshSize+q],g[Y*o.meshSize+H],te);return Ve.lerp(fe,xe,ie)},Zc=Wl(o.cultivatedDataBase64),jr={[ki.Cotton]:3,[ki.Maize]:2,[ki.Wheat]:1,[ki.Stubble]:0,[ki.Soil]:0,[ki.Alfalfa]:3},Vs=(g,y)=>{if(En(Zc,g,y)<.3*255)return 0;const M=op(g/E,y/E);return M.margin?0:jr[M.crop]},Qc=14e3,Fr=new kr(1,1,1),Li=new Xe({color:10987588,roughness:1}),Rn=new Pa(Fr,Li,Qc);Rn.instanceMatrix.setUsage(ru),Rn.count=0,Rn.frustumCulled=!1,k.add(Rn);const Ks=3e4,os=14e3,qr=24e3,Gr=6e3,Nn=new Ur(.008*E,.012*E,.82*E,4);Nn.translate(0,.41*E,0);const la=new Ur(.018*E,.028*E,.15*E,5);la.translate(0,.88*E,0);const ga=new Ur(.018*E,.028*E,2.05*E,5);ga.translate(0,1.025*E,0);const $n=new $t;$n.setAttribute("position",new ct([0,.65,0,.34,.98,.035,0,.88,0,0,.9,0,-.31,1.28,-.025,0,1.13,0,0,1.16,0,.035,1.52,.32,0,1.38,0,0,1.38,0,-.02,1.73,-.27,0,1.57,0].map(g=>g*E),3)),$n.computeVertexNormals();const Ps=new Ur(.036*E,.052*E,.2*E,8);Ps.translate(.065*E,1.2*E,0);const Ic=new js(.012*E,4,3),ji=new $t;ji.setAttribute("position",new ct([-.018,0,0,.018,0,0,0,.42,0,0,0,-.018,0,0,.018,0,.42,0].map(g=>g*E),3)),ji.computeVertexNormals();const Fi=new Xe({color:12100680,roughness:.96}),ul=new Xe({color:13151572,roughness:.91}),Ys=new Xe({color:4486700,roughness:.96}),To=new Xe({color:4027948,roughness:.98,side:it}),Co=new Xe({color:13018409,roughness:.88}),fl=new Xe({color:15057728,roughness:.82}),_o=new Xe({color:6916668,roughness:1,side:it}),ta=new Pa(Nn,Fi,Ks),qi=new Pa(la,ul,Ks),Gi=new Pa(ga,Ys,os),eo=new Pa($n,To,os),zo=new Pa(Ps,Co,os),Vr=new Pa(Ic,fl,Gr),Ws=new Pa(ji,_o,qr),Vi=[Ws,ta,qi,Gi,eo,zo,Vr];for(const g of Vi)g.instanceMatrix.setUsage(ru),g.count=0,g.frustumCulled=!1,k.add(g);let Kr=Number.POSITIVE_INFINITY,ls=Number.POSITIVE_INFINITY,ss=0,Dn=0;const Yt=new In,is=new cu,rs=new ot,Ao=new ot,Jc=new ot(0,1,0),Ki=(g,y)=>{const M=g/E*y,z=M<520,O=z?Ve.clamp(M*.62,12,230):Ve.clamp(M*.58,100,1150),q=z?O<=24?.28:O<=55?.55:O<=120?1.15:2.1:O<=320?3.2:O<=650?5.5:9,D=Math.hypot(ue.target.x-Kr,ue.target.z-ls)/E,H=Math.abs(O-ss)/Math.max(1,ss);if(D<q*3&&H<.12&&Dn===q)return;Kr=ue.target.x,ls=ue.target.z,ss=O,Dn=q;const Y=(Kr+1.6)/E,te=(ls+1.6)/E;let ie=0,fe=0,xe=0,he=0,we=0;const _e=Math.floor((Y-O)/q),Ce=Math.ceil((Y+O)/q),He=Math.floor((te-O)/q),qe=Math.ceil((te+O)/q);for(let Oe=He;Oe<=qe;Oe+=1)for(let Le=_e;Le<=Ce;Le+=1){const je=(Le+.12+ft(Le,Oe,72)*.76)*q,Ue=(Oe+.12+ft(Le,Oe,73)*.76)*q,Ge=je-Y,Ye=Ue-te;if(Ge*Ge+Ye*Ye>O*O)continue;const Ne=-1.6+je*E,ze=-1.6+Ue*E;if(Ne<=-1.6||Ne>=1.6||ze<=-1.6||ze>=1.6)continue;const Se=Vs(Ne,ze);if(Se<1||Se>3||En(Ja,Ne,ze)>48)continue;const Be=Math.max(0,En(Ke,Ne,ze)-o.stats.minElevation)*E,et=op(Ne/E,ze/E).rowAngle;if(is.setFromAxisAngle(Jc,et+(ft(Le,Oe,75)-.5)*.035),!z){if(ie>=Qc)continue;const Qe=q*(2.2+ft(Le,Oe,76)*1.4);rs.set(Ne,Be+(Se===1?.34:Se===2?.72:.18)*E,ze),Ao.set(Qe*E,(Se===1?.55:Se===2?1.25:.3)*E,.24*E),Yt.compose(rs,is,Ao),Rn.setMatrixAt(ie,Yt),Rn.setColorAt(ie,new Lt(Se===1?11116867:Se===2?5208622:7440444)),ie+=1;continue}const Fe=.86+ft(Le,Oe,77)*.26,We=(ft(Le,Oe,78)-.5)*.08;if(is.setFromEuler(new Nh(We,et+ft(Le,Oe,79)*.12,We*.6)),rs.set(Ne,Be,ze),Ao.set(1,Fe,1),Yt.compose(rs,is,Ao),Se===3&&fe<qr)Ws.setMatrixAt(fe,Yt),Ws.setColorAt(fe,new Lt().setHSL(.22+ft(Le,Oe,80)*.06,.38,.28+ft(Le,Oe,81)*.12)),fe+=1;else if(Se===1&&xe<Ks)ta.setMatrixAt(xe,Yt),qi.setMatrixAt(xe,Yt),xe+=1;else if(Se===2&&he<os){if(Gi.setMatrixAt(he,Yt),eo.setMatrixAt(he,Yt),zo.setMatrixAt(he,Yt),Ge*Ge+Ye*Ye<196)for(let Qe=0;Qe<12&&we<Gr;Qe+=1){const pt=Qe%6,xt=Math.floor(Qe/6),St=et+pt/6*Math.PI*2;rs.set(Ne+Math.cos(St)*.054*E,Be+(1.145+xt*.07)*E*Fe,ze+Math.sin(St)*.054*E),Ao.set(.78,1.18,.78),Yt.compose(rs,is.identity(),Ao),Vr.setMatrixAt(we,Yt),we+=1}he+=1}}Rn.count=ie,Ws.count=fe,ta.count=xe,qi.count=xe,Gi.count=he,eo.count=he,zo.count=he,Vr.count=we;for(const Oe of[Rn,...Vi])Oe.instanceMatrix.needsUpdate=!0,Oe.instanceColor&&(Oe.instanceColor.needsUpdate=!0)},Mt=(g,y)=>Math.max(0,En(Ke,g,y)-o.stats.minElevation)*E,nt=G instanceof Jo?new ox({camera:G,dom:N.domElement,groundHeight:Mt,metresToScene:E,halfExtent:Je}):null,$a=nt?(()=>{const g=document.createElement("div");g.style.cssText="position:absolute;z-index:4;top:14px;right:14px;display:flex;gap:1px;border:1px solid rgba(255,255,255,.16);background:rgba(9,13,11,.78);backdrop-filter:blur(14px)";const y="padding:7px 10px;border:0;background:transparent;color:#9da8a3;font-size:11px;cursor:pointer",M=document.createElement("button");M.style.cssText=y;const z=document.createElement("button");return z.style.cssText=y,g.append(M,z),P.appendChild(g),{root:g,roamButton:M,modeButton:z}})():null,cs=()=>{!nt||!$a||($a.roamButton.textContent=nt.active?"轨道视角 (R)":"自由漫游 (R)",$a.roamButton.style.background=nt.active?"var(--accent, #d7ff72)":"transparent",$a.roamButton.style.color=nt.active?"#11160f":"#9da8a3",$a.modeButton.style.display=nt.active?"":"none",$a.modeButton.textContent=nt.walking?"步行 → 飞行 (G)":"飞行 → 步行 (G)")};let Eo=null;const Ro=g=>{!nt||!Eo||(g&&!nt.active?(nt.enter(!1),Eo.enabled=!1):!g&&nt.active&&(nt.exit(),Eo.enabled=!0,Eo.target.copy(nt.groundTarget),Eo.update()),cs())},Pr=g=>{const y=g.target;y&&/^(INPUT|SELECT|TEXTAREA)$/.test(y.tagName)||g.ctrlKey||g.metaKey||g.altKey||(g.code==="KeyR"?Ro(!nt?.active):g.code==="KeyG"&&nt?.active&&(nt.setWalking(!nt.walking),cs()))};nt&&$a&&(Eo=ue,$a.roamButton.onclick=()=>Ro(!nt.active),$a.modeButton.onclick=()=>{nt.setWalking(!nt.walking),cs()},window.addEventListener("keydown",Pr),cs());const hl=new Aa,dl=[],$c=[],ml=[],Xs=(g,y,M)=>{const O=new Uint8Array(65536);for(let D=0;D<128;D+=1)for(let H=0;H<128;H+=1){const Y=D%24,te=H%18,ie=Y>5&&Y<18&&te>4&&te<14&&(H+D+M)%11!==0,fe=Y===0||te===0,xe=(H*17+D*31+M*13)%17-8,he=(D*128+H)*4,we=ie?y:g;O[he]=Ve.clamp(we[0]+xe+(fe?7:0),0,255),O[he+1]=Ve.clamp(we[1]+xe+(fe?7:0),0,255),O[he+2]=Ve.clamp(we[2]+xe+(fe?7:0),0,255),O[he+3]=255}const q=new ha(O,128,128,Qn);return q.wrapS=Ea,q.wrapT=Ea,q.magFilter=sa,q.minFilter=tl,q.generateMipmaps=!0,q.colorSpace=yo,q.repeat.set(2.8,3.8),q.needsUpdate=!0,ml.push(q),q},Pi=new Map,Tu=(o.materialTextures?.length??0)>0,Yi=(g,y,M)=>{if(!o.materialTextures?.length)return null;const z=Pi.get(`${g}|${y[0]}|${y[1]}`);if(z)return z;const O=o.materialTextures.find(Y=>Y.name===g);if(!O)return null;const q=atob(O.data),D=new Uint8Array(q.length);for(let Y=0;Y<q.length;Y+=1)D[Y]=q.charCodeAt(Y);const H=new ha(D,O.width,O.height,Qn);return H.wrapS=Ea,H.wrapT=Ea,H.magFilter=sa,H.minFilter=tl,H.generateMipmaps=!0,H.colorSpace=yo,H.repeat.set(y[0],y[1]),H.needsUpdate=!0,Pi.set(`${g}|${y[0]}|${y[1]}`,H),M.push(H),H};Yi("facade/residential",[1/22,1/30],ml)??Xs([144,151,150],[36,66,77],3),Yi("facade/glass",[1/43,1/25],ml)??Xs([96,122,130],[18,47,59],7),Yi("facade/stone",[1/7,1/6],ml)??Xs([177,166,144],[48,66,69],11),Yi("facade/residential",[1/24,1/32],ml)??Xs([146,108,91],[42,58,63],17);const pl=new Map,to=g=>{const y=`v${g%Zs.length}`;let M=pl.get(y);return M||(M=[],pl.set(y,M)),y},lt=1e3*E,st=o.worldSizeKm*.5,us={generateTopUV(){return[new Zt,new Zt,new Zt]},generateSideWallUV(g,y,M,z,O,q){const D=M*3,H=z*3,Y=Math.hypot(y[H]-y[D],y[H+1]-y[D+1])/E,te=Math.max(1,Math.round(Y/3))*3,ie=(fe,xe)=>new Zt(xe,y[fe*3+2]/E);return[ie(M,0),ie(z,te),ie(O,te),ie(q,0)]}},kn=8,fs=12,Zs=[{base:[198,188,168],window:[96,104,112],cols:2,sill:.34},{base:[176,179,176],window:[88,97,106],cols:2,sill:.32},{base:[216,211,197],window:[112,142,154],cols:3,sill:.28},{base:[156,100,80],window:[64,56,54],cols:2,sill:.36,brick:!0},{base:[208,196,168],window:[98,118,128],cols:3,sill:.3},{base:[150,151,149],window:[80,92,100],cols:4,sill:.24,band:!0},{base:[190,148,120],window:[84,90,96],cols:2,sill:.32},{base:[132,136,142],window:[98,130,142],cols:3,sill:.3},{base:[76,90,100],window:[134,170,186],cols:4,glass:!0},{base:[66,80,88],window:[120,160,152],cols:5,glass:!0},{base:[90,94,106],window:[150,152,160],cols:4,glass:!0},{base:[112,98,90],window:[128,150,158],cols:3,glass:!0},{base:[58,62,70],window:[110,150,168],cols:6,glass:!0},{base:[168,170,172],window:[96,118,130],cols:5,glass:!0},{base:[122,96,72],window:[150,138,116],cols:4,glass:!0},{base:[70,92,96],window:[128,164,170],cols:5,glass:!0},{base:[214,212,206],window:[104,116,126],cols:4,sill:.26},{base:[142,138,130],window:[88,96,104],cols:4,sill:.26,band:!0},{base:[186,172,148],window:[96,110,118],cols:3,sill:.3},{base:[84,86,90],window:[118,128,136],cols:5,sill:.22},{base:[226,222,212],window:[100,110,118],cols:2,sill:.4},{base:[164,132,96],window:[76,64,54],cols:2,sill:.36},{base:[142,74,60],window:[70,58,52],cols:2,sill:.36,brick:!0},{base:[172,178,164],window:[92,104,110],cols:3,sill:.34}],Yr=new Map,vl=[],ao=g=>{const y=g%Zs.length,M=Yr.get(y);if(M)return M;const z=Zs[y],O=kn*32,q=fs*32,D=new Uint8Array(O*q*4);let H=y*131+17;const Y=()=>(H=H*1664525+1013904223>>>0,H/4294967296),te=(he,we)=>{const _e=Math.sin(he*127.1+we*311.7+y*74.7)*43758.5453;return _e-Math.floor(_e)},ie=he=>te(he*7.3,y*3.1);for(let he=0;he<q;he++)for(let we=0;we<O;we++){const _e=(he+.5)/q,Ce=(we+.5)/O,He=Math.floor(_e*fs),qe=_e*fs-He,Oe=Math.floor(Ce*kn*z.cols),Le=Ce*kn*z.cols-Oe,je=ie(He),Ue=.8+(je-.5)*.14,Ge=z.glass?.1:Math.max(.26,.32+(z.sill??.3)*.4-(je-.5)*.18),Ye=z.glass&&Le>.92;let Ne;if(Le<(z.glass?.92:.6)&&qe>Ge&&qe<Ue&&!Ye){const Se=te(Oe+y*31,He*17.3+Math.floor(y*5.7)),Be=te(Oe+71,He+43),et=Be>.66&&qe>Ue-(Be-.66)?34:14*(qe-Ge);Ne=z.window.map(Fe=>Fe*(.5+Se*.85)+et+(Y()-.5)*8)}else qe>.9||qe<.08?Ne=z.base.map(Se=>Se*.55+8):Ye?Ne=z.base.map(Se=>Se*.45):(Ne=z.base.map(Se=>Se+(Y()-.5)*10),z.brick&&he%7<2&&(Ne=Ne.map(Se=>Se+16)));const ze=(he*O+we)*4;for(let Se=0;Se<3;Se++)D[ze+Se]=Ve.clamp(Ne[Se],0,255);D[ze+3]=255}const fe=new ha(D,O,q);fe.wrapS=fe.wrapT=Ea,fe.magFilter=sa,fe.minFilter=tl,fe.generateMipmaps=!0,fe.colorSpace=yo,fe.needsUpdate=!0,fe.repeat.set(1/(3*kn),1/(3.2*fs));const xe=z.glass?new Xe({map:fe,roughness:.34,metalness:.45,vertexColors:!0,side:it,envMapIntensity:.85}):new Xe({map:fe,roughness:.82,vertexColors:!0,side:it,envMapIntensity:.55});return Yr.set(y,xe),vl.push(xe),xe},Qs=[.4,.41,.4],Un=ea?[]:o.modernCities?.length?o.modernCities.map(g=>({style:"modernChinese",streets:[],blocks:g.blocks,buildings:g.buildings.map(y=>({id:y.id,parcelId:y.parcelId,footprint:y.footprint,courtyard:null,height_metres:y.heightMetres,floors:y.floors,variant:y.variant,style:y.style,pitched:y.pitched,tierRing:y.tierRing,podiumFloors:y.podiumFloors,facade:y.facade,podiumHeightMetres:y.podiumHeightMetres,windowBays:y.windowBays,balconyBays:y.balconyBays,entranceCount:y.entranceCount,roof:y.roof})),parcels:g.parcels.map(y=>({boundary:y.ring,landUse:y.useType})),sdRoads:[],hdRoads:g.hdRoads.map(y=>({id:y.id,class:y.class,widthMetres:y.widthMetres,pathKm:y.centreline.map(M=>[M.x_km,M.y_km]),lanesForward:y.lanesForward,lanesBackward:y.lanesBackward,medianMetres:y.medianMetres,layer:y.layer,structure:y.structure,lanes:y.lanes,connectors:y.connectors})),lanes:g.lanes??g.hdRoads.flatMap(y=>y.lanes??[]),connectors:g.connectors??g.hdRoads.flatMap(y=>y.connectors??[]),junctions:g.junctions??[],river:g.river?{centerline:g.river,widthMetres:g.riverWidthMetres??64}:void 0,compounds:g.compounds??[],trees:g.trees??[]})):o.cities??[],gn=[],Wi=[],Is=[];let hs=0;const gl=22e4,Xi=(g,y,M)=>{if(hs>=gl||g.length<3)return;let z=0;for(let D=0;D<g.length;D+=1){const H=g[(D+1)%g.length];z+=g[D].x*H.z-H.x*g[D].z}const O=z>0,q=Ve.clamp(Math.floor(M/3.25)-1,1,28);for(let D=0;D<g.length&&hs<gl;D+=1){const H=g[D],Y=g[(D+1)%g.length],te=Y.x-H.x,ie=Y.z-H.z,fe=Math.hypot(te,ie),xe=fe*Pe;if(xe<7)continue;const he=te/Math.max(1e-9,fe),we=ie/Math.max(1e-9,fe),_e=O?we:-we,Ce=O?-he:he,He=Ve.clamp(Math.floor(xe/5.4),1,30),qe=fe/He,Oe=Math.min(.78,qe*.31);for(let Le=0;Le<q&&hs<gl;Le+=1){const je=(Le+1)*3.25+.38;if(je+1.45>M)break;const Ue=y+je*E,Ge=Ue+1.38*E;for(let Ye=0;Ye<He&&hs<gl;Ye+=1){const Ne=H.x+he*qe*(Ye+.5)+_e*.012*E,ze=H.z+we*qe*(Ye+.5)+Ce*.012*E,Se=Oe*E,Be=Ne-he*Se,et=ze-we*Se,Fe=Ne+he*Se,We=ze+we*Se,Qe=gn.length/3;gn.push(Be,Ue,et,Fe,Ue,We,Fe,Ge,We,Be,Ge,et);for(let pt=0;pt<4;pt+=1)Wi.push(_e,0,Ce);Is.push(Qe,Qe+1,Qe+2,Qe,Qe+2,Qe+3),hs+=1}}}},Dt=(g,y)=>{const M=Ve.clamp(y,0,1),z=g,O=z.transparent===!0;if(z.transparent=!0,z.opacity!==void 0&&(z.opacity=M),z.depthWrite!==void 0){const q=M>.985;z.depthWrite!==q&&(z.depthWrite=q,g.needsUpdate=!0)}O||(g.needsUpdate=!0)},Jt=(g,y,M)=>1-Ve.smoothstep(g,y,M),yl=(g,y,M)=>Ve.smoothstep(g,y,M);let Js=0;const No={curtain:[8,9,10,11,12,13,14,15],residential:[0,1,3,22,23],stone:[18,19,16],other:[4,5,6,7,17,20]};for(const g of Un)for(const y of g.buildings??[]){if(Js>=8e3)break;if(y.footprint.length<3)continue;const M=y.footprint[0],z=ze=>{const Se=Math.sin(M.x_km*1271+M.y_km*3117+l.seed*.013+ze)*43758.5453;return Se-Math.floor(Se)},O=String(y.facade??"").toLowerCase(),q=O.includes("curtain")?No.curtain:O.includes("brick")?No.residential:O.includes("stone")?No.stone:No.other,D=q[Math.floor(z(1)*q.length)],H=to(D),Y=y.footprint.map(ze=>({x:(ze.x_km-st)*lt,z:(ze.y_km-st)*lt})),te=new b1;te.moveTo(Y[0].x,-Y[0].z);for(const ze of Y.slice(1))te.lineTo(ze.x,-ze.z);if(te.closePath(),y.courtyard&&y.courtyard.length>=3){const ze=new Dg,Se=y.courtyard.map(Be=>({x:(Be.x_km-st)*lt,z:(Be.y_km-st)*lt}));ze.moveTo(Se[0].x,-Se[0].z);for(const Be of Se.slice(1))ze.lineTo(Be.x,-Be.z);ze.closePath(),te.holes.push(ze)}const ie=Y.reduce((ze,Se)=>ze+Se.x,0)/Y.length,fe=Y.reduce((ze,Se)=>ze+Se.z,0)/Y.length,xe=new kg(te,{depth:y.height_metres*E,bevelEnabled:!1,curveSegments:1,steps:1,UVGenerator:us});xe.rotateX(-Math.PI/2),xe.translate(0,Mt(ie,fe)+.08*E,0),xe.computeVertexNormals();const he=xe.attributes.position,we=new Float32Array(he.count*3).fill(1),_e=xe.attributes.uv.array,Ce=.82+z(2)*.36,He=(z(3)-.5)*.15,qe=[Ce*(1+He),Ce,Ce*(1-He)],Oe=3*Math.floor(z(4)*kn),Le=3.2*Math.floor(z(5)*fs),je=y.floors??0,Ue=je>0&&y.height_metres>0?3.2*je/y.height_metres:1,Ge=new ot,Ye=new ot,Ne=new ot;for(let ze=0;ze<he.count;ze+=3)if(Ge.fromBufferAttribute(he,ze),Ye.fromBufferAttribute(he,ze+1),Ne.fromBufferAttribute(he,ze+2),Ye.sub(Ge),Ne.sub(Ge),Ge.crossVectors(Ye,Ne),Math.abs(Ge.y)>.9*Ge.length())for(let Se=0;Se<3;Se+=1)we[(ze+Se)*3]=Qs[0],we[(ze+Se)*3+1]=Qs[1],we[(ze+Se)*3+2]=Qs[2],_e[(ze+Se)*2]=.02,_e[(ze+Se)*2+1]=.06;else for(let Se=0;Se<3;Se+=1){const Be=(ze+Se)*2;_e[Be]+=Oe,_e[Be+1]=_e[Be+1]*Ue+Le,we[(ze+Se)*3]=qe[0],we[(ze+Se)*3+1]=qe[1],we[(ze+Se)*3+2]=qe[2]}xe.setAttribute("color",new Qt(we,3)),xe.attributes.uv.needsUpdate=!0,dl.push(xe),pl.get(H).push(xe),Tu||Xi(Y,Mt(ie,fe)+.1*E,y.height_metres),Js+=1}for(const[g,y]of pl){if(y.length===0)continue;const M=_n(y,!1);if(!M)continue;M.computeBoundingSphere(),$c.push(M);const z=Number(g.slice(1)),O=new mt(M,ao(z));O.castShadow=!0,O.receiveShadow=!0,hl.add(O)}hl.visible=!1,k.add(hl);const Cu=6500,Wr=13e3,Xr=4,Do=Number(new URLSearchParams(window.location.search).get("cityslice")),Zi=g=>Number.isFinite(Do)&&Do>0?Do:g>.06?Math.min(250,g*200):Xr,Zr=7,_u=4*1024*1024;let On=null,ko=null,xl=null,wl=null,Qr=null;const e0=()=>{ko?.cancel(),ko=null,xl=null,wl&&(wl.layer.dispose(),wl=null)},t0=g=>{e0(),On&&(On.dispose(),On=null),g&&(Dp(g.textures),ko=Rp(g),xl=g,new ot((g.origin[0]-st)*lt,0,(g.origin[1]-st)*lt))},zu=(g,y)=>{const M=(y.origin[0]-st)*lt,z=(y.origin[1]-st)*lt;g.group.scale.setScalar(E),g.group.rotation.y=-y.rotationRadians;const O=Mt(M,z);g.group.position.set(M,O+.12*E,z),g.group.updateMatrixWorld(!0);const q=[];g.group.traverse(he=>{he!==g.group&&(he.matrixAutoUpdate=!1);const we=he;we.geometry&&(we.isMesh||we.isInstancedMesh)&&(q.push(we),we.userData.wasVisible=we.visible,we.layers.set(Zr),we.visible=!1)});const D=new Map;for(const he of q){const we=he.material.uuid;D.has(we)||D.set(we,D.size)}q.sort((he,we)=>D.get(he.material.uuid)-D.get(we.material.uuid));const[H,Y,te,ie]=y.extentM,fe=Math.max(te-H,ie-Y,200)*.75*E,xe=new Jo(120,1,fe*.05,fe*12);xe.position.set(M,O+fe*1.1,z),xe.up.set(0,0,-1),xe.lookAt(M,O,z),xe.layers.set(Zr),xe.updateMatrixWorld(!0),k.add(g.group),wl={layer:g,pieces:q,next:0,camera:xe},Qr??=new Fs(8,8,{type:il})},a0=g=>{let y=0;for(const M in g.geometry.attributes)y+=g.geometry.attributes[M].array.byteLength;return g.geometry.index&&(y+=g.geometry.index.array.byteLength),y},Au=g=>{const y=g>.06&&!(Do>0);if(ko&&xl){if(ko.step(Zi(g))&&ko.layer){const Y=ko.layer,te=xl;ko=null,xl=null,zu(Y,te)}return}if(!wl)return;const M=wl,z=performance.now(),O=[],q=new Set;let D=0;const H=y?24:3;for(;M.next<M.pieces.length&&D<_u*(y?8:1);){const Y=M.pieces[M.next],te=Y.material.uuid;if(q.size>=H&&!q.has(te))break;q.add(te),M.next+=1,D+=a0(Y),Y.visible=!!Y.userData.wasVisible,O.push(Y)}if(O.length>0){const Y=Qr,te=N.shadowMap.needsUpdate;N.shadowMap.needsUpdate=!1,N.setRenderTarget(Y),N.render(k,M.camera),N.setRenderTarget(null),N.shadowMap.needsUpdate=te;for(const ie of O)ie.visible=!1;Ka("cityWarmSliceMaxMs",performance.now()-z),Ka(`cityWarm${M.next}Ms`,performance.now()-z)}if(M.next>=M.pieces.length){for(const Y of M.pieces)Y.visible=!!Y.userData.wasVisible,Y.layers.set(0);On=M.layer,wl=null,console.info("[city] whole-city layer mounted"),Ka("cityMountedAtS",performance.now()/1e3),N.shadowMap.needsUpdate=!0}};d.current=t0,t0(x.current);const Qi=o.modernCities??[],Uo=Qi.map(()=>null),n0=g=>{const y=Qi[g],M=J3(y,{toScene:(z,O)=>[(z-st)*lt,(O-st)*lt],heightAt:Mt,metresToScene:E});k.add(M.mesh),M.water&&k.add(M.water),Uo[g]=M},Ir=g=>{const y=Uo[g];y&&(k.remove(y.mesh),y.water&&k.remove(y.water),y.dispose(),Uo[g]=null)},Eu=9e3;let o0=0;const Ru=()=>{if(o0+=1,Ls||o0%30!==1)return;let g=-1,y=Eu;Qi.forEach((M,z)=>{const O=It[z];if(!O)return;const q=(O.xKm-st)*lt-G.position.x,D=(O.yKm-st)*lt-G.position.z,H=Math.hypot(q,D)*Pe;H<y&&(y=H,g=z)}),Uo.forEach((M,z)=>{M&&z!==g&&Ir(z)}),g>=0&&!Uo[g]&&n0(g)};ea||Qi.forEach((g,y)=>n0(y));const l0=()=>{ea&&Ru();const g=On?x.current:null;Uo.forEach((y,M)=>{const z=It[M];if(!y||!z)return;const O=g!==null&&Math.hypot(g.origin[0]-z.xKm,g.origin[1]-z.yKm)<.05;y.mesh.visible===O&&(y.mesh.visible=!O),y.water&&(y.water.visible=!O)})},$s=(o.modernCities??[]).map(()=>null);let s0=0;const i0=new URLSearchParams(window.location.search).has("tilelog");Th.log=i0;const Nu=Number(new URLSearchParams(window.location.search).get("tilebudget"))||(A.current?.tileBudgetMs??as.tileBudgetMs),Du=g=>{(o.modernCities??[]).forEach((y,M)=>{const z=y.frame.origin,O=(z.x_km-st)*lt,q=(z.y_km-st)*lt,D=Math.hypot(O-G.position.x,q-G.position.z)*Pe;let H=$s[M];if(!H&&D<Cu){const te=Number(new URLSearchParams(window.location.search).get("tileload"))||(A.current?.tileLoadM??0);H=new y3(M,t2,(fe,xe,he)=>{Uo[M]?.setTileHidden(fe,xe,he)},te>0?te:void 0);const ie=Mt(O,q);H.group.scale.setScalar(E),H.group.rotation.y=-y.frame.rotationRadians,H.group.position.set(O,ie+.12*E,q),H.group.updateMatrixWorld(!0),k.add(H.group),$s[M]=H}if(!H)return;if(D>Wr){H.dispose(),k.remove(H.group),$s[M]=null;return}const Y=H.group.worldToLocal(G.position.clone());H.update(Y,Nu),H.tick(g,D,G),s0+=1,i0&&s0%30===0&&console.log(`[tiles] city ${M} camera ${Y.x.toFixed(0)},${Y.z.toFixed(0)} ${JSON.stringify(H.summary())}`)})},ds=new $t;gn.length>0&&(ds.setAttribute("position",new ct(gn,3)),ds.setAttribute("normal",new ct(Wi,3)),ds.setIndex(Is),ds.computeBoundingSphere());const Jr=new Xe({color:2506569,roughness:.34,metalness:.34,emissive:463126,emissiveIntensity:.08,side:it,polygonOffset:!0,polygonOffsetFactor:-1,polygonOffsetUnits:-1}),$r=new mt(ds,Jr);$r.visible=!1,hl.add($r);const ec=new Map,ei=(g,y,M={})=>{const z=ec.get(g);if(z)return z;let O=g.length*131+7;const q=()=>(O=O*1664525+1013904223>>>0,O/4294967296),D=M.size??256,H=new Uint8Array(D*D*4),Y=new Float32Array(D*D);let te=!1;for(let xe=0;xe<D;xe++)for(let he=0;he<D;he++){const we=y(he,xe,q),_e=(xe*D+he)*4;for(let Ce=0;Ce<3;Ce++)H[_e+Ce]=Ve.clamp(we[Ce],0,255);H[_e+3]=255,we.length>3&&(te=!0,Y[xe*D+he]=we[3])}const ie=new ha(H,D,D);ie.wrapS=ie.wrapT=Ea,ie.magFilter=sa,ie.minFilter=tl,ie.generateMipmaps=!0,ie.colorSpace=yo,ie.anisotropy=16,ie.needsUpdate=!0;const fe=new Xe({map:ie,roughness:M.roughness??.95,metalness:M.metalness??0});if(te){const xe=M.bump??2.2,he=new Uint8Array(D*D*4);for(let _e=0;_e<D;_e++)for(let Ce=0;Ce<D;Ce++){const He=Y[_e*D+(Ce+D-1)%D],qe=Y[_e*D+(Ce+1)%D],Oe=Y[(_e+D-1)%D*D+Ce],Le=Y[(_e+1)%D*D+Ce],je=(He-qe)*xe,Ue=(Oe-Le)*xe,Ge=Math.hypot(je,Ue,1)||1,Ye=(_e*D+Ce)*4;he[Ye]=(je/Ge*.5+.5)*255,he[Ye+1]=(Ue/Ge*.5+.5)*255,he[Ye+2]=(1/Ge*.5+.5)*255,he[Ye+3]=255}const we=new ha(he,D,D);we.wrapS=we.wrapT=Ea,we.magFilter=sa,we.minFilter=tl,we.generateMipmaps=!0,we.needsUpdate=!0,fe.normalMap=we,fe.normalScale=new Zt(M.normalScale??.6,M.normalScale??.6)}return ec.set(g,fe),fe},ti=()=>ei("asphalt",(g,y,M)=>{const z=Math.sin(g*.043+Math.sin(y*.031)*2.7)*Math.cos(y*.037+g*.017)*6,O=(M()-.5)*22,q=(M()-.5)*13,D=M()<.045?24:0,H=62+z+O*.5+q+D;return[H*.97,H,H*1.05,.5+(q+D)/56+(O<-9?-.14:0)]},{roughness:.97,bump:1.7,normalScale:.5}),ku=()=>ei("paving",(g,y,M)=>{const z=Math.floor(y/16),O=z%2*16,q=(g+O)%32,D=y%16,H=q<2||D<2?-30:0,Y=(Math.floor((g+O)/32)+z)%2?5:0,te=Math.sin((g+z*11)*.021)*Math.cos(y*.019)*7,ie=(M()-.5)*7,fe=152+H+Y+te+ie;return[fe,fe*.985,fe*.94,.6+(H?-.42:0)+(M()-.5)*.08]},{roughness:.88,bump:2.6,normalScale:.7}),r0=()=>ei("grass",(g,y,M)=>{const z=Math.sin(g*.09+y*.05)*Math.sin(y*.07+1.3)*10,O=Math.sin(g*.017+1.1)*Math.cos(y*.013)>.74,q=M()<.09?20:(M()-.5)*13,D=[76+z+q,98+z+q,54+z*.7+q*.8];return O&&(D[0]+=32,D[1]+=16,D[2]-=6),[...D,.5+q/60+(M()-.5)*.3]},{roughness:.98,bump:1.4,normalScale:.55}),ms=new Aa,Ii=[],ai=[],c0=[],Oo=ti().map,Uu=Oo,u0=Oo,Ou=ku().map,Ji={boulevard:new Xe({map:Oo,color:9211789,roughness:.9,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2}),avenue:new Xe({map:Uu,color:9474446,roughness:.93,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2}),street:new Xe({map:u0,color:9737359,roughness:.95,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2}),service:new Xe({map:u0,color:10066580,roughness:.98,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2})},$i=new Xe({map:Ou,color:11908266,roughness:.98,polygonOffset:!0,polygonOffsetFactor:-1,polygonOffsetUnits:-1}),bl={boulevard:[],avenue:[],street:[],service:[]},Ml=(g,y,M,z,O=0)=>{const q=(g.x_km-st)*lt,D=(g.y_km-st)*lt,H=(y.x_km-st)*lt,Y=(y.y_km-st)*lt,te=Math.hypot(H-q,Y-D)*Pe,ie=Math.max(1,Math.ceil(te/90)),fe=[],xe=[];for(let _e=0;_e<=ie;_e+=1){const Ce=_e/ie,He=Ve.lerp(q,H,Ce),qe=Ve.lerp(D,Y,Ce),Oe=H-q,Le=Y-D,je=Math.max(1e-9,Math.hypot(Oe,Le)),Ue=-Le/je,Ge=Oe/je,Ye=M*E*.5,Ne=Mt(He,qe)+(z+O)*E;fe.push(He+Ue*Ye,Ne,qe+Ge*Ye,He-Ue*Ye,Ne,qe-Ge*Ye)}for(let _e=0;_e<ie;_e+=1){const Ce=_e*2;xe.push(Ce,Ce+2,Ce+1,Ce+1,Ce+2,Ce+3)}const he=new $t;he.setAttribute("position",new ct(fe,3));const we=[];for(let _e=0;_e<fe.length;_e+=3)we.push(fe[_e]*Pe/4,fe[_e+2]*Pe/4);return he.setAttribute("uv",new ct(we,2)),he.setIndex(xe),he.computeVertexNormals(),he},tc=(g,y,M,z,O=0)=>{if(!g||!y||!Number.isFinite(z)||(z??0)<=0)return;const q=M==="expressway"||M==="arterial"?"boulevard":M==="collector"?"avenue":M==="local"?"street":M,D=["boulevard","avenue","street","service"].includes(q??"")?q:"street",H=Ml(g,y,z+5,.045,O),Y=Ml(g,y,z,.075,O);ai.push(H),bl[D].push(Y)};for(const g of Un){for(const y of g.streets??[])tc(y.from,y.to,y.class,y.widthMetres??y.width_metres);for(const y of[...g.sdRoads??[],...g.hdRoads??[]]){const M=("widthMetres"in y?y.widthMetres:void 0)??("width_metres"in y?y.width_metres:void 0),z=("pathKm"in y?y.pathKm:void 0)??("path_km"in y?y.path_km:void 0);if(z&&z.length>=2)for(let O=0;O+1<z.length;O+=1)tc({x_km:z[O][0],y_km:z[O][1]},{x_km:z[O+1][0],y_km:z[O+1][1]},y.class,M,Number(y.layer??0)>0?6:0);else"from"in y&&"to"in y&&y.from&&y.to&&tc(y.from,y.to,y.class,M)}}const Sl=ai.length>0?_n(ai,!1):null;for(const g of ai)g.dispose();Sl&&(Sl.computeBoundingSphere(),ms.add(new mt(Sl,$i)),Ii.push(Sl));for(const g of Object.keys(bl)){const y=bl[g];if(y.length===0)continue;const M=_n(y,!1);for(const z of y)z.dispose();M&&(M.computeBoundingSphere(),ms.add(new mt(M,Ji[g])),Ii.push(M))}ms.visible=!1,k.add(ms);const ni=new Aa,ac=[],oi=new Map,yn={polygonOffset:!0,polygonOffsetFactor:-6,polygonOffsetUnits:-6},Ma={white:new zn({color:15330276,transparent:!0,opacity:.92,side:it,depthWrite:!1,...yn}),yellow:new zn({color:15123291,transparent:!0,opacity:.96,side:it,depthWrite:!1,...yn}),median:new Xe({color:8225402,roughness:.9,transparent:!0,opacity:.95,side:it,depthWrite:!1,...yn}),paving:new Xe({color:9407872,roughness:.96,transparent:!0,opacity:.85,side:it,depthWrite:!1,...yn}),arrow:new zn({color:14674143,transparent:!0,opacity:.95,side:it,depthWrite:!1,...yn}),crosswalk:new zn({color:15921380,transparent:!0,opacity:.9,side:it,depthWrite:!1,...yn}),connectorLeft:new zn({color:13620428,transparent:!0,opacity:.3,side:it,depthWrite:!1,...yn}),connectorRight:new zn({color:13620428,transparent:!0,opacity:.3,side:it,depthWrite:!1,...yn}),connectorThrough:new zn({color:13620428,transparent:!0,opacity:.3,side:it,depthWrite:!1,...yn})},er=(g,y)=>{const M=oi.get(y);M?M.push(g):oi.set(y,[g])},Bn=(g,y=0)=>{const M=g.map(z=>({...z,x:(z.x_km-st)*lt,z:(z.y_km-st)*lt}));return M.map((z,O)=>{const q=M[Math.max(0,O-1)],D=M[Math.min(M.length-1,O+1)],H=D.x-q.x,Y=D.z-q.z,te=Math.max(1e-9,Math.hypot(H,Y));return{x:z.x-Y/te*y*E,z:z.z+H/te*y*E}})},li=(g,y,M)=>{if(g.length<2)return null;const z=[],O=[];for(let D=0;D<g.length;D+=1){const H=g[Math.max(0,D-1)],Y=g[Math.min(g.length-1,D+1)],te=Y.x-H.x,ie=Y.z-H.z,fe=Math.max(1e-9,Math.hypot(te,ie)),xe=-ie/fe,he=te/fe,we=y*E*.5,_e=Mt(g[D].x,g[D].z)+M*E;z.push(g[D].x+xe*we,_e,g[D].z+he*we,g[D].x-xe*we,_e,g[D].z-he*we)}for(let D=0;D+1<g.length;D+=1){const H=D*2;O.push(H,H+2,H+1,H+1,H+2,H+3)}const q=new $t;return q.setAttribute("position",new ct(z,3)),q.setIndex(O),q.computeVertexNormals(),q},ps=(g,y,M,z,O)=>{const q=li(Bn(g,y),M,z);q&&er(q,O)},Bu=(g,y,M,z,O,q,D=.1)=>{const H=Bn(g,y);for(let Y=0;Y+1<H.length;Y+=1){const te=H[Y],ie=H[Y+1],xe=Math.hypot(ie.x-te.x,ie.z-te.z)*Pe;for(let he=0;he<xe;he+=z+O){const we=Math.min(xe,he+z);if(we<=he+.05)continue;const _e=he/Math.max(1e-9,xe),Ce=we/Math.max(1e-9,xe),He=li([{x:Ve.lerp(te.x,ie.x,_e),z:Ve.lerp(te.z,ie.z,_e)},{x:Ve.lerp(te.x,ie.x,Ce),z:Ve.lerp(te.z,ie.z,Ce)}],M,D);He&&er(He,q)}}},nc=(g,y,M,z="straight",O=.12)=>{const q=Bn(g,y);if(q.length<2)return;let D=0;for(let Be=0;Be+1<q.length;Be+=1)D+=Math.hypot(q[Be+1].x-q[Be].x,q[Be+1].z-q[Be].z);const H=Math.max(2*E,D-16*E);let Y=0,te=q[0],ie=q[1];for(let Be=0;Be+1<q.length;Be+=1){const et=Math.hypot(q[Be+1].x-q[Be].x,q[Be+1].z-q[Be].z);if(Y+et>=H){te=q[Be],ie=q[Be+1];break}Y+=et}const fe=ie.x-te.x,xe=ie.z-te.z,he=Math.max(1e-9,Math.hypot(fe,xe)),we=fe/he,_e=xe/he,Ce=-_e,He=we,qe={x:te.x+we*Math.min(8*E,he*.45),z:te.z+_e*Math.min(8*E,he*.45)},Oe=4.8*E,Le=1.35*E,je={x:qe.x+we*Oe*.55,z:qe.z+_e*Oe*.55},Ue={x:qe.x-we*Oe*.45,z:qe.z-_e*Oe*.45},Ge={x:qe.x-we*Oe*.05,z:qe.z-_e*Oe*.05},Ye=z==="left"?-1:z==="right"?1:0,Ne=[je,{x:Ge.x+Ce*Le,z:Ge.z+He*Le},Ue,{x:Ge.x-Ce*Le,z:Ge.z-He*Le}];if(Ye!==0){const Be=Ye*1.2*E;Ne[0]={x:Ne[0].x+Ce*Be,z:Ne[0].z+He*Be}}const ze=Mt(qe.x,qe.z)+O*E,Se=new $t;Se.setAttribute("position",new ct(Ne.flatMap(Be=>[Be.x,ze,Be.z]),3)),Se.setIndex([0,1,2,0,2,3]),Se.computeVertexNormals(),er(Se,M)};for(const g of Un){for(const y of g.hdRoads??[]){const M=y,z=M.centreline??M.pathKm?.map(([fe,xe])=>({x_km:fe,y_km:xe}))??M.path_km?.map(([fe,xe])=>({x_km:fe,y_km:xe}))??[];if(z.length<2)continue;const O=Number(M.layer??0)>0?6:0,q=M.lanes??[],D=Math.max(1,q.length?Math.max(...q.map(fe=>Number(fe.indexFromCurb??fe.index??0)+1)):y.class==="expressway"||y.class==="arterial"?3:y.class==="collector"?2:1),H=(y.widthMetres??10)*.5;ps(z,-H+.35,.14,.11+O,Ma.white),ps(z,H-.35,.14,.11+O,Ma.white);const Y=(y.widthMetres??10)/Math.max(2,D*2),te=q.length>0?[-1,1].flatMap(fe=>{const xe=q.filter(he=>Number(he.direction??fe)===fe).map(he=>Math.abs(Number(he.offsetMetres??0))).filter(he=>Number.isFinite(he)).sort((he,we)=>he-we);return xe.slice(0,-1).map((he,we)=>fe*((he+xe[we+1])*.5))}):[-1,1].flatMap(fe=>Array.from({length:Math.max(0,D-1)},(xe,he)=>fe*(he+1)*Y));for(const fe of te)Bu(z,fe,.13,y.class==="expressway"?6:3,y.class==="expressway"?9:5,Ma.white,.1+O);const ie=Number(M.medianMetres??0);ie>.3?ps(z,0,ie*.85,.115+O,Ma.median):(y.class==="arterial"||y.class==="expressway")&&ps(z,0,.16,.12+O,Ma.yellow);for(const fe of q){const xe=Number(fe.offsetMetres??0),we=(fe.markings??[]).find(Ce=>String(Ce.kind).toLowerCase()==="arrow")?.arrow,_e=Number(fe.direction??1)<0?z.slice().reverse():z;we&&nc(_e,xe,Ma.arrow,String(we).toLowerCase().includes("left")?"left":String(we).toLowerCase().includes("right")?"right":"straight",.12+O)}}for(const y of g.lanes??[]){const M=y.path;if(M&&M.length>=2){const z=Number(y.direction??1)<0?M.slice().reverse():M;for(const O of y.markings??[])String(O.kind).toLowerCase()==="arrow"&&nc(z,Number(y.offsetMetres??0),Ma.arrow,String(O.arrow??"straight").toLowerCase().includes("left")?"left":String(O.arrow??"").toLowerCase().includes("right")?"right":"straight")}}for(const y of[...g.connectors??[],...(g.junctions??[]).flatMap(M=>M.connectors??[])]){const M=y.path??y.centreline;if(!M||M.length<2)continue;const z=String(y.movement??"through").toLowerCase(),O=z.includes("left")?Ma.connectorLeft:z.includes("right")?Ma.connectorRight:Ma.connectorThrough;ps(M,0,y.widthMetres??.22,.14,O),nc(M,0,O,z)}for(const y of g.junctions??[])for(const M of y.crosswalks??[]){if(M.length<2)continue;const z=M[0],O=M[M.length-1],q=O.x_km-z.x_km,D=O.y_km-z.y_km,H=Math.hypot(q,D);if(H<.001)continue;const Y=-D/H,te=q/H;for(let ie=-3;ie<=3;ie+=1){const fe=ie*.9/1e3,xe={x_km:z.x_km+Y*fe-q/H*2/1e3,y_km:z.y_km+te*fe-D/H*2/1e3},he={x_km:z.x_km+Y*fe+q/H*2/1e3,y_km:z.y_km+te*fe+D/H*2/1e3};ps([xe,he],0,.45,.15,Ma.crosswalk)}}}for(const[g,y]of oi){if(y.length===0)continue;const M=y.length===1?y[0]:_n(y,!1);if(!M){for(const z of y)z.dispose();continue}if(M!==y[0])for(const z of y)z.dispose();M.computeBoundingSphere(),ac.push(M),ni.add(new mt(M,g))}ni.visible=!1,k.add(ni);const en=new Aa,Oa=[],Tl=new Map,si=(g,y)=>{const M=Tl.get(y);M?M.push(g):Tl.set(y,[g])},tr=[],oc=new Map,lc=[],ii=[],sc=[],Za=[],ri=new Xe({color:13617078,roughness:.86,transparent:!0,opacity:.96}),no=new Xe({color:7828331,roughness:.74,transparent:!0,opacity:.96}),Cl=new Xe({color:3423042,roughness:.46,metalness:.12,transparent:!0,opacity:.98}),ar=new Xe({color:6581616,roughness:.72,transparent:!0,opacity:.78}),oo=new Xe({color:9410197,roughness:.82,transparent:!0,opacity:.94}),Bo=new Xe({color:6716805,roughness:.36,metalness:.08,transparent:!0,opacity:.85}),Hn=(g,y,M,z,O,q,D,H=0)=>{const Y=new kr(z*E,O*E,q*E);Y.rotateY(-H),Y.translate(g,y,M),si(Y,D)},f0=(g,y,M,z)=>{const O=Bn([g])[0],q=Bn([y])[0];if(!O||!q)return;const D=Math.hypot(q.x-O.x,q.z-O.z)*Pe;if(D<1.2)return;const H=Math.atan2(q.z-O.z,q.x-O.x),Y=(O.x+q.x)*.5,te=(O.z+q.z)*.5,ie=Mt(Y,te)+M*E*.5;Hn(Y,ie,te,D,M,.28,z,H),Hn(Y,ie+M*E*.53,te,D+.1,.12,.44,no,H)},_l=g=>g?.toLowerCase().includes("curtain")?7046542:g?.toLowerCase().includes("stone")?11642255:g?.toLowerCase().includes("brick")?11109747:8752269;for(const g of Un){for(const y of g.compounds??[]){const M=y.boundary??y.wallRing;if(!M||M.length<3)continue;for(let O=0;O<M.length;O+=1)f0(M[O],M[(O+1)%M.length],y.fenceHeightMetres??1.8,ri);const z=y.gatePoints??[];if(z.length>=2){const O=Bn([z[0]])[0],q=Bn([z[1]])[0],D=(O.x+q.x)*.5,H=(O.z+q.z)*.5,Y=Math.atan2(q.z-O.z,q.x-O.x),te=-Math.sin(Y),ie=Math.cos(Y),fe=Mt(D,H);Hn(D-te*5.5*E,fe+2.1*E,H-ie*5.5*E,.9,4.2,.9,no,Y),Hn(D+te*5.5*E,fe+2.1*E,H+ie*5.5*E,.9,4.2,.9,no,Y),Hn(D,fe+3.4*E,H,12.4,1.15,.45,Cl,Y),Hn(D,fe+1*E,H,.22,1.8,.18,Cl,Y)}for(const O of y.paths??[]){const q=li(Bn(O),(y.roadWidthMetres??5)+.3,.12);q&&si(q,Ma.paving)}}for(const y of g.buildings??[]){if(y.footprint.length<3)continue;const M=Bn(y.footprint),z=Mt(M.reduce((xe,he)=>xe+he.x,0)/M.length,M.reduce((xe,he)=>xe+he.z,0)/M.length),O=y,q=Number(O.heightMetres??O.height_metres??3.2),D=Number(y.floors??Math.max(1,Math.round(q/3.2))),H=Number(y.podiumHeightMetres??0);if(H>0){const xe=li([...M,M[0]],.24,0);if(xe){const he=xe.attributes.position;for(let we=0;we<he.count;we+=1)he.setY(we,z+H*E);he.needsUpdate=!0,si(xe,oo)}}const Y=_l(y.facade);let te=oc.get(Y);te||(te=new Xe({color:Y,roughness:.56,metalness:y.facade?.toLowerCase().includes("curtain")?.18:.02,transparent:!0,opacity:.9}),oc.set(Y,te),tr.push(te));const ie=y.balconyBays&&y.balconyBays>0?2:4;for(let xe=1;xe<D;xe+=ie){const he=li([...M,M[0]],y.balconyBays&&y.balconyBays>0?.34:.16,0);if(!he)continue;const we=he.attributes.position,_e=z+xe*3.2*E;for(let Ce=0;Ce<we.count;Ce+=1)we.setY(Ce,_e);we.needsUpdate=!0,si(he,y.balconyBays&&y.balconyBays>0?ar:te)}const fe=Math.max(1,Math.min(8,Number(y.entranceCount??1)));for(let xe=0;xe<fe;xe+=1){const he=M[xe%M.length],we=M[(xe+1)%M.length],_e=(xe+.5)/fe,Ce=Ve.lerp(he.x,we.x,_e),He=Ve.lerp(he.z,we.z,_e),qe=we.x-he.x,Oe=we.z-he.z;Hn(Ce,z+1.15*E,He,1.4,2.3,.08,Bo,Math.atan2(Oe,qe))}}for(const y of g.junctions??[])for(const M of y.signalHeads??[]){const z=M.position;if(!z)continue;const O=(z.x_km-st)*lt,q=(z.y_km-st)*lt,D=Mt(O,q),H=Number(M.heightMetres??5.8);Hn(O,D+H*E*.5,q,.12,H,.12,Cl);const Y=String(M.aspects?.[0]??"red").toLowerCase(),te=new Xe({color:Y.includes("green")?5821053:Y.includes("yellow")?15188815:14110029,emissive:Y.includes("green")?1457444:Y.includes("yellow")?4799250:4592403,emissiveIntensity:.55,roughness:.3,transparent:!0,opacity:.98});ii.push(te);const ie=new js(.22*E,8,6);ie.translate(O,D+(H-.45)*E,q),lc.push(ie),en.add(new mt(ie,te))}}for(const[g,y]of Tl){if(y.length===0)continue;const M=y.length===1?y[0]:_n(y,!1);if(!M){for(const z of y)z.dispose();continue}if(M!==y[0])for(const z of y)z.dispose();M.computeBoundingSphere(),Oa.push(M),en.add(new mt(M,g))}const nr=new Xe({color:11777193,roughness:.85});Za.push(nr);const ic=[4157496,5013312,3629871,5671493],rc=new Map,Hu=g=>{let y=rc.get(g);return y||(y=new Xe({color:g,roughness:.95,flatShading:!0}),rc.set(g,y),Za.push(y)),y},ci=new Map,Lu=(g,y,M,z,O,q)=>{let D=q>>>0;const H=()=>(D=D*1664525+1013904223>>>0,D/4294967296),Y=new js(z,7,5);Y.scale(1,O,1),Y.translate(g,y+z*O*.62,M);const te=Hu(ic[Math.floor(H()*ic.length)]),ie=ci.get(te);ie?ie.push(Y):ci.set(te,[Y])},cc=(()=>{const y=new Uint8Array(16384);let M=9137;const z=()=>(M=M*1664525+1013904223>>>0,M/4294967296),O=Array.from({length:10},()=>({x:6+z()*52,w:2.1+z()*2.5,lean:(z()-.5)*20,tint:z()}));for(let D=0;D<64;D++)for(let H=0;H<64;H++){const Y=1-D/64;let te=-1;for(const fe of O){const xe=fe.x+fe.lean*(1-Y);if(Math.abs(H-xe)<fe.w*(.3+Y*.7)){te=fe.tint;break}}const ie=(D*64+H)*4;y[ie]=58+te*34,y[ie+1]=te<0?0:124+te*58-Y*22,y[ie+2]=48+te*26,y[ie+3]=te<0?0:255}const q=new ha(y,64,64);return q.magFilter=sa,q.minFilter=tl,q.generateMipmaps=!0,q.colorSpace=yo,q.needsUpdate=!0,new Xe({map:q,alphaTest:.5,side:it,roughness:.95,vertexColors:!0})})();Za.push(cc);{const g=[],y=[],M=[],z=[];let O=0,q=4200,D=5151;const H=()=>(D=D*1664525+1013904223>>>0,D/4294967296),Y=(te,ie,fe,xe)=>{if(q--<=0)return;const he=.75+H()*.45;for(let we=0;we<2;we++){const _e=H()*Math.PI+we*Math.PI/2,Ce=Math.cos(_e)*xe/2,He=Math.sin(_e)*xe/2;g.push(te-Ce,fe,ie-He,te+Ce,fe,ie+He,te+Ce,fe+xe*.95,ie+He,te-Ce,fe+xe*.95,ie-He),y.push(0,0,1,0,1,1,0,1);for(let qe=0;qe<4;qe++)M.push(he,he*(.95+H()*.12),he*.88);z.push(O,O+1,O+2,O,O+2,O+3),O+=4}};for(const te of o.modernCities??[]){for(const Ce of te.parcels??[]){if(!String(Ce.useType??"").toLowerCase().includes("park")||!Ce.ring||Ce.ring.length<3)continue;let qe=1/0,Oe=-1/0,Le=1/0,je=-1/0;for(const Ge of Ce.ring)qe=Math.min(qe,Ge.x_km),Oe=Math.max(Oe,Ge.x_km),Le=Math.min(Le,Ge.y_km),je=Math.max(je,Ge.y_km);const Ue=Math.min(24,Math.max(3,Math.round((Oe-qe)*(je-Le)*1e6*.03)));for(let Ge=0;Ge<Ue*3&&Ge<90;Ge++){const Ye=qe+H()*(Oe-qe),Ne=Le+H()*(je-Le),ze=(Ye-st)*lt,Se=(Ne-st)*lt;Y(ze,Se,Mt(ze,Se)+.06*E,.55*E*(.75+H()*.5)*12.5)}}for(const Ce of te.hdRoads??[]){const He=Number(Ce.medianMetres??0);if(He<1.5||Ce.bridge||Number(Ce.layer??0)!==0)continue;const qe=Ce.centreline;if(!qe||qe.length<2)continue;const Oe=qe.map(je=>({x:(je.x_km-st)*lt,z:(je.y_km-st)*lt})),Le=Ce.class==="expressway";for(let je=0;je+1<Oe.length;je++){const Ue=Oe[je],Ge=Oe[je+1],Ye=Math.hypot(Ge.x-Ue.x,Ge.z-Ue.z)*Pe,Ne=Math.max(1,Math.round(Ye/2.2));for(let ze=0;ze<Ne;ze++){const Se=(ze+.5)/Ne,Be=Ue.x+(Ge.x-Ue.x)*Se,et=Ue.z+(Ge.z-Ue.z)*Se,Fe=Mt(Be,et)+.1*E,We=(H()-.5)*Math.max(.3,He*.42)*E,Qe=-((Ge.z-Ue.z)/Math.max(1e-6,Math.hypot(Ge.x-Ue.x,Ge.z-Ue.z))),pt=(Ge.x-Ue.x)/Math.max(1e-6,Math.hypot(Ge.x-Ue.x,Ge.z-Ue.z));if(Le){const xt=new kr(Ye/Ne*E*1.05,.8*E,.35*E);xt.rotateY(-Math.atan2(Ge.z-Ue.z,Ge.x-Ue.x)),xt.translate(Be,Fe+.4*E,et);const St=ci.get(nr);St?St.push(xt):ci.set(nr,[xt]);continue}Lu(Be+Qe*We,Fe,et+pt*We,(.42+H()*.4)*E*12.5*.09+.42*E,.7+H()*.3,je*31+ze*7+(Ce.id??0)*977>>>0),H()<.35&&Y(Be,et,Fe,(.4+H()*.25)*E*12.5*.09+.3*E)}}}const ie=[],fe=[];for(const Ce of te.hdRoads??[]){if(Number(Ce.layer??0)!==0||Ce.class!=="arterial"&&Ce.class!=="collector")continue;const He=Ce.centreline;if(!He||He.length<2)continue;const qe=He.map(Le=>({x:(Le.x_km-st)*lt,z:(Le.y_km-st)*lt}));let Oe=0;for(let Le=0;Le+1<qe.length;Le++){const je=qe[Le],Ue=qe[Le+1],Ge=Math.hypot(Ue.x-je.x,Ue.z-je.z),Ye=(Ue.x-je.x)/Math.max(1e-9,Ge),Ne=(Ue.z-je.z)/Math.max(1e-9,Ge);let ze=Oe;for(;ze<Ge;){const Se=Math.round((ze+Oe)/(35*E))%2===0?1:-1,Be=je.x+Ye*ze,et=je.z+Ne*ze,Fe=Math.atan2(-Ne,Ye),We=-Ne*Se,Qe=Ye*Se,pt=Be+We*(Ce.widthMetres*.5+4.5)*E,xt=et+Qe*(Ce.widthMetres*.5+4.5)*E,St=Mt(pt,xt),Kt=new Ur(.06*E,.1*E,7.6*E,6);Kt.translate(pt,St+3.8*E,xt),ie.push(Kt);const Ut=2.4*E,Ot=new kr(Ut,.09*E,.09*E);Ot.translate(Ut/2,0,0),Ot.rotateY(Fe),Ot.translate(pt,St+7.45*E,xt),ie.push(Ot);const pa=new kr(.3*E,.13*E,.8*E);pa.translate(Ut-.25*E,-.14*E,0),pa.rotateY(Fe),pa.translate(pt,St+7.45*E,xt),fe.push(pa),ze+=35*E}Oe+=Ge}}const xe=new Xe({color:4871520,roughness:.6}),he=new Xe({color:14213864,roughness:.4});if(Za.push(xe,he),ie.length){const Ce=_n(ie,!1);for(const He of ie)He.dispose();if(Ce){Ce.computeBoundingSphere();const He=new mt(Ce,xe);He.castShadow=!0,en.add(He)}}if(fe.length){const Ce=_n(fe,!1);for(const He of fe)He.dispose();Ce&&(Ce.computeBoundingSphere(),en.add(new mt(Ce,he)))}const we=new Xe({color:10134696,roughness:.5,metalness:.35});Za.push(we);const _e=[];for(const Ce of te.hdRoads??[]){if(Number(Ce.layer??0)!==0||Ce.class!=="arterial"||Ce.bridge)continue;const He=Ce.centreline;if(!He||He.length<2)continue;const qe=He.map(Oe=>({x:(Oe.x_km-st)*lt,z:(Oe.y_km-st)*lt}));for(const Oe of[-1,1])for(let Le=0;Le+1<qe.length;Le++){const je=qe[Le],Ue=qe[Le+1],Ge=Math.hypot(Ue.x-je.x,Ue.z-je.z)*Pe,Ye=Math.max(1,Math.round(Ge/3)),Ne=-((Ue.z-je.z)/Math.max(1e-9,Math.hypot(Ue.x-je.x,Ue.z-je.z))),ze=(Ue.x-je.x)/Math.max(1e-9,Math.hypot(Ue.x-je.x,Ue.z-je.z)),Se=Oe*(Ce.widthMetres*.5+3.6)*E;for(let Be=0;Be<Ye;Be++){const et=Be/Ye,Fe=(Be+1)/Ye,We=je.x+(Ue.x-je.x)*et+Ne*Se,Qe=je.z+(Ue.z-je.z)*et+ze*Se,pt=je.x+(Ue.x-je.x)*Fe+Ne*Se,xt=je.z+(Ue.z-je.z)*Fe+ze*Se,St=Mt((We+pt)/2,(Qe+xt)/2),Kt=Math.atan2(-(xt-Qe),pt-We),Ut=Math.max(.05,Math.hypot(pt-We,xt-Qe));for(const pa of[.52,1.02]){const Tt=new kr(Ut,.05*E,.045*E);Tt.rotateY(-Kt),Tt.translate((We+pt)/2,St+pa*E,(Qe+xt)/2),_e.push(Tt)}const Ot=new Ur(.022*E,.022*E,1.06*E,5);Ot.translate(pt,St+.53*E,xt),_e.push(Ot)}}}if(_e.length){const Ce=_n(_e,!1);for(const He of _e)He.dispose();if(Ce){Ce.computeBoundingSphere();const He=new mt(Ce,we);He.castShadow=!0,en.add(He)}}}for(const[te,ie]of ci){if(ie.length===0)continue;const fe=ie.length===1?ie[0]:_n(ie,!1);if(!fe)continue;fe.computeBoundingSphere();const xe=new mt(fe,te);en.add(xe)}if(O>0){const te=new $t;te.setAttribute("position",new ct(g,3)),te.setAttribute("uv",new ct(y,2)),te.setAttribute("color",new ct(M,3)),te.setIndex(z),te.computeVertexNormals(),en.add(new mt(te,cc))}}en.visible=!1,k.add(en);const uc=[6259528,7311698,5141312,8231509,9084254].map(g=>new Lt(g));let ui=null;const xn=()=>{if(ui)return ui;const g=64,y=new Uint8Array(g*g*4);let M=9931;const z=()=>(M=M*1664525+1013904223>>>0,M/4294967296);for(let q=0;q<26;q++){const D=6+z()*52,H=6+z()*52,Y=z()*Math.PI,te=5.5+z()*5.5,ie=2.4+z()*2.4,fe=Math.cos(Y),xe=Math.sin(Y),he=.72+z()*.36;for(let we=0;we<g;we++)for(let _e=0;_e<g;_e++){const Ce=_e+.5-D,He=we+.5-H,qe=Ce*fe+He*xe,Oe=-Ce*xe+He*fe;if(qe*qe/(te*te)+Oe*Oe/(ie*ie)>1)continue;const Le=(we*g+_e)*4,je=226*he;y[Le]=je,y[Le+1]=je,y[Le+2]=je,y[Le+3]=255}}const O=new ha(y,g,g);return O.colorSpace=yo,O.magFilter=sa,O.minFilter=tl,O.generateMipmaps=!0,O.needsUpdate=!0,ui=O,O},fi=new Xe({map:xn(),color:16777215,vertexColors:!0,roughness:.88,side:it,alphaTest:.45}),Qa=new Xe({color:7035205,roughness:.95});Za.push(fi,Qa);const vs=(g,y,M,z,O)=>{let q=O>>>0;const D=()=>(q=q*1664525+1013904223>>>0,q/4294967296),H=z*(.36+D()*.12),Y=[],te=[],ie=[];let fe=0;const xe=(ze,Se,Be,et,Fe,We,Qe,pt)=>{const xt=et-ze,St=Fe-Se,Kt=We-Be,Ut=Math.hypot(xt,St,Kt)||.01,Ot=xt/Ut,pa=St/Ut,Tt=Kt/Ut;let La=-pa,Ca=Ot,ja=0;const ln=Math.hypot(La,Ca,ja);ln<.05?(La=1,Ca=0,ja=0):(La/=ln,Ca/=ln,ja/=ln);const Bl=pa*ja-Tt*Ca,Pn=Tt*La-Ot*ja,Wo=Ot*Ca-pa*La,Fa=5;for(let qt=0;qt<Fa;qt++){const Gt=qt/Fa*Math.PI*2,Ti=(qt+1)/Fa*Math.PI*2,Xo=(Ci,gr,ho)=>{const yr=Math.cos(ho)*gr,xr=Math.sin(ho)*gr;return[ze+Ot*Ut*Ci+La*yr+Bl*xr,Se+pa*Ut*Ci+Ca*yr+Pn*xr,Be+Tt*Ut*Ci+ja*yr+Wo*xr,Math.cos(ho)*La+Math.sin(ho)*Bl,Math.cos(ho)*Ca+Math.sin(ho)*Pn,Math.cos(ho)*ja+Math.sin(ho)*Wo]},uo=Xo(0,Qe,Gt),Zo=Xo(0,Qe,Ti),qa=Xo(1,pt,Gt),fo=Xo(1,pt,Ti);Y.push(uo[0],uo[1],uo[2],qa[0],qa[1],qa[2],fo[0],fo[1],fo[2],Zo[0],Zo[1],Zo[2]),te.push(uo[3],uo[4],uo[5],qa[3],qa[4],qa[5],fo[3],fo[4],fo[5],Zo[3],Zo[4],Zo[5]),ie.push(fe,fe+1,fe+2,fe,fe+2,fe+3),fe+=4}};xe(0,0,0,0,H,0,.07+z*.032,.05+z*.016);const he=8+Math.floor(D()*4),we=[],_e=[],Ce=[],He=[],qe=[];let Oe=0;const Le=(ze,Se,Be,et,Fe,We,Qe,pt,xt)=>{let St=-We,Kt=0,Ut=et;const Ot=Math.hypot(St,Kt,Ut);Ot<.05?(St=1,Kt=0,Ut=0):(St/=Ot,Kt/=Ot,Ut/=Ot);const pa=Fe*Ut-We*Kt,Tt=We*St-et*Ut,La=et*Kt-Fe*St,Ca=Qe*.5,ja=et*.4,ln=Fe*.4+1,Bl=We*.4,Pn=Math.hypot(ja,ln,Bl)||1,Wo=[[-1,-1],[1,-1],[1,1],[-1,1]];for(const[Fa,qt]of Wo)we.push(ze+(St*Fa+pa*qt)*Ca,Se+(Kt*Fa+Tt*qt)*Ca,Be+(Ut*Fa+La*qt)*Ca),qe.push(ja/Pn,ln/Pn,Bl/Pn);He.push(0,0,1,0,1,1,0,1);for(let Fa=0;Fa<4;Fa++)_e.push(pt.r*xt,pt.g*xt,pt.b*xt);Ce.push(Oe,Oe+1,Oe+2,Oe,Oe+2,Oe+3),Oe+=4};for(let ze=0;ze<he;ze++){const Se=(ze+D()*.7)*(Math.PI*2/he),Be=H*(.55+ze/he*.6),et=z*(.16+D()*.16),Fe=Math.cos(Se)*et,We=Math.sin(Se)*et,Qe=Be+z*(.18+D()*.24);xe(0,Be,0,Fe,Qe,We,.05,.02);const pt=z*(.16+D()*.08),xt=22+Math.floor(D()*10),St=uc[Math.floor(D()*uc.length)];for(let Kt=0;Kt<xt;Kt++){const Ut=D()*Math.PI*2,Ot=Math.acos(2*D()-1),pa=pt*(.35+D()*.75),Tt=Fe+Math.sin(Ot)*Math.cos(Ut)*pa,La=Qe+Math.cos(Ot)*pa*.85,Ca=We+Math.sin(Ot)*Math.sin(Ut)*pa,ja=D()*Math.PI*2,ln=Math.acos(2*D()-1),Bl=Math.sin(ln)*Math.cos(ja),Pn=Math.cos(ln)*.6,Wo=Math.sin(ln)*Math.sin(ja),Fa=z*(.15+D()*.13),qt=Math.max(0,Math.min(1,(La-.4*z)/(z*.9))),Gt=(.74+D()*.36)*(.78+.3*qt);Le(Tt,La,Ca,Bl,Pn,Wo,Fa,St,Gt)}}const je=E,Ue=new $t,Ge=[];for(const ze of Y)Ge.push(ze*je);Ue.setAttribute("position",new ct(Ge,3)),Ue.setAttribute("normal",new ct(te,3)),Ue.setAttribute("uv",new ct(new Array(fe*2).fill(0),2)),Ue.setIndex(ie),Ue.translate(g,y,M);const Ye=new $t,Ne=[];for(const ze of we)Ne.push(ze*je);return Ye.setAttribute("position",new ct(Ne,3)),Ye.setAttribute("color",new ct(_e,3)),Ye.setAttribute("normal",new ct(qe,3)),Ye.setAttribute("uv",new ct(He,2)),Ye.setIndex(Ce),Ye.translate(g,y,M),{wood:Ue,leaves:Ye}},hi=Un.flatMap(g=>g.trees??[]);{const y=Math.max(1,Math.ceil(hi.length/1200)),M=[],z=[];let O=0;for(let H=0;H<hi.length;H+=y){const Y=hi[H],te=Y?.point??{x_km:Y?.x_km??0,y_km:Y?.y_km??0},ie=(te.x_km-st)*lt,fe=(te.y_km-st)*lt,xe=Mt(ie,fe),he=Ve.clamp(Number(Y?.heightMetres??10),4,26),we=vs(ie,xe,fe,he,(Y?.id??O)*7919+17>>>0);M.push(we.wood),z.push(we.leaves),O+=1}const q=M.length?_n(M,!1):null;for(const H of M)H.dispose();const D=z.length?_n(z,!1):null;for(const H of z)H.dispose();if(q){q.computeBoundingSphere();const H=new mt(q,Qa);H.castShadow=!0,en.add(H),sc.push(q)}if(D){D.computeBoundingSphere();const H=new mt(D,fi);en.add(H),sc.push(D)}}const zl=new Aa,di=[],or=[],lo={residential:new Xe({color:9410192,roughness:1,transparent:!0,opacity:.34,depthWrite:!1}),commercial:new Xe({color:10917753,roughness:.98,transparent:!0,opacity:.38,depthWrite:!1}),green:new Xe({color:6193500,roughness:1,transparent:!0,opacity:.42,depthWrite:!1})},lr={residential:[],commercial:[],green:[]},Al=new Aa,wn=[],h0=[],Sa=new Xe({color:2977402,roughness:.2,metalness:.08,transparent:!0,opacity:.84,depthWrite:!1});for(const g of Un){for(const M of g.parcels??[]){if(!M.boundary||M.boundary.length<3)continue;const z=M.boundary.map(ie=>({x:(ie.x_km-st)*lt,z:(ie.y_km-st)*lt})),O=new b1;O.moveTo(z[0].x,-z[0].z);for(const ie of z.slice(1))O.lineTo(ie.x,-ie.z);O.closePath();const q=new Ug(O);q.rotateX(-Math.PI/2);const D=z.reduce((ie,fe)=>ie+fe.x,0)/z.length,H=z.reduce((ie,fe)=>ie+fe.z,0)/z.length;q.translate(0,Mt(D,H)+.032*E,0);const Y=(("landUse"in M?M.landUse:"land_use"in M?M.land_use:void 0)??"residential").toLowerCase(),te=Y.includes("park")||Y.includes("green")||Y.includes("water")?"green":Y.includes("commercial")||Y.includes("office")||Y.includes("mixed")?"commercial":"residential";lr[te].push(q),di.push(q)}const y=g.river;if(y){const M=("centerline_km"in y?y.centerline_km:void 0)??("path_km"in y?y.path_km:void 0),O=("centerline"in y?y.centerline:void 0)??("path"in y?y.path:void 0)??M?.map(([D,H])=>({x_km:D,y_km:H}))??[],q=("widthMetres"in y?y.widthMetres:void 0)??("width_metres"in y?y.width_metres:void 0)??24;for(let D=0;D+1<O.length;D+=1){const H=Ml(O[D],O[D+1],q,.055);wn.push(H),h0.push(H)}}}for(const g of Object.keys(lr)){const y=lr[g];if(y.length===0)continue;const M=_n(y,!1);M&&(M.computeBoundingSphere(),zl.add(new mt(M,lo[g])),or.push(M))}const gs=wn.length>0?_n(wn,!1):null;gs&&(gs.computeBoundingSphere(),Al.add(new mt(gs,Sa)),wn.length=0,wn.push(gs));for(const g of di)g.dispose();for(const g of h0)g.dispose();zl.visible=!1,Al.visible=!1,k.add(zl,Al);const Ln=r0();for(const g of o.modernCities??[]){const y=g.nodes??[];if(y.length===0)continue;let M=1/0,z=-1/0,O=1/0,q=-1/0;for(const He of y)M=Math.min(M,He.point.x_km),z=Math.max(z,He.point.x_km),O=Math.min(O,He.point.y_km),q=Math.max(q,He.point.y_km);const D=.12;M-=D,z+=D,O-=D,q+=D;const H=18,Y=(M-st)*lt,te=(z-st)*lt,ie=(O-st)*lt,fe=(q-st)*lt,xe=[],he=[],we=[];for(let He=0;He<=H;He+=1)for(let qe=0;qe<=H;qe+=1){const Oe=Y+(te-Y)*qe/H,Le=ie+(fe-ie)*He/H;xe.push(Oe,Mt(Oe,Le)+.02*E,Le),he.push(Oe/E/4,Le/E/4)}for(let He=0;He<H;He+=1)for(let qe=0;qe<H;qe+=1){const Oe=He*(H+1)+qe;we.push(Oe,Oe+H+1,Oe+1,Oe+1,Oe+H+1,Oe+H+2)}const _e=new $t;_e.setAttribute("position",new ct(xe,3)),_e.setAttribute("uv",new ct(he,2)),_e.setIndex(we),_e.computeVertexNormals();const Ce=new mt(_e,Ln);Ce.renderOrder=-1,hl.add(Ce)}const mi=new Aa,El=new Aa,so=new Xe({color:5066316,roughness:.93,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2}),pi=new Xe({color:7955527,roughness:1,polygonOffset:!0,polygonOffsetFactor:-2,polygonOffsetUnits:-2}),vi=new zn({color:15197400,polygonOffset:!0,polygonOffsetFactor:-4,polygonOffsetUnits:-4}),io=new zn({color:14200114,polygonOffset:!0,polygonOffsetFactor:-4,polygonOffsetUnits:-4}),sr=[],Ia=o.worldSizeKm*.5,ys=g=>{if(g.length<2)return[];let y=g.map(([O,q])=>[O,q]);for(let O=0;O<2;O+=1){const q=[y[0]];for(let D=0;D+1<y.length;D+=1){const H=y[D],Y=y[D+1];q.push([H[0]*.75+Y[0]*.25,H[1]*.75+Y[1]*.25]),q.push([H[0]*.25+Y[0]*.75,H[1]*.25+Y[1]*.75])}q.push(y[y.length-1]),y=q}const M=[];let z=0;for(let O=0;O+1<y.length;O+=1){const q=y[O],D=y[O+1],H=Math.hypot(D[0]-q[0],D[1]-q[1])*1e3,Y=Math.max(1,Math.ceil(H/80));for(let te=O===0?0:1;te<=Y;te+=1){const ie=te/Y,fe=Ve.lerp(q[0],D[0],ie),xe=Ve.lerp(q[1],D[1],ie),he=(fe-Ia)*1e3*E,we=(xe-Ia)*1e3*E;if(M.length>0){const _e=M[M.length-1];z+=Math.hypot(he-_e.x,we-_e.z)*Pe}M.push({x:he,z:we,y:Mt(he,we)+.06*E,distanceMetres:z})}}return M.map((O,q)=>{const D=M[Math.max(0,q-1)],H=M[Math.min(M.length-1,q+1)],Y=Math.max(1e-9,Math.hypot(H.x-D.x,H.z-D.z));return{...O,nx:-(H.z-D.z)/Y,nz:(H.x-D.x)/Y}})},jn=(g,y,M=0)=>{const z=[],O=[],q=y*E*.5,D=M*E;for(const Y of g){const te=Y.x+Y.nx*D,ie=Y.z+Y.nz*D;z.push(te+Y.nx*q,Y.y,ie+Y.nz*q,te-Y.nx*q,Y.y,ie-Y.nz*q)}for(let Y=0;Y+1<g.length;Y+=1){const te=Y*2;O.push(te,te+2,te+1,te+1,te+2,te+3)}const H=new $t;return H.setAttribute("position",new ct(z,3)),H.setIndex(O),H.computeVertexNormals(),sr.push(H),H},xs=(g,y,M)=>{const z=[],O=[],q=y*E*.5;for(let H=0;H+1<g.length;H+=1){const Y=g[H],te=g[H+1],ie=te.distanceMetres-Y.distanceMetres;let fe=Y.distanceMetres;for(;fe<te.distanceMetres;){const xe=fe%9,he=xe<3?fe:fe+(9-xe),we=Math.min(te.distanceMetres,he+3);if(he>=te.distanceMetres||we<=he)break;const _e=(he-Y.distanceMetres)/Math.max(ie,1e-6),Ce=(we-Y.distanceMetres)/Math.max(ie,1e-6),He=z.length/3;for(const qe of[_e,Ce]){const Oe=Ve.lerp(Y.nx,te.nx,qe),Le=Ve.lerp(Y.nz,te.nz,qe),je=Math.max(1e-9,Math.hypot(Oe,Le)),Ue=Oe/je,Ge=Le/je,Ye=Ve.lerp(Y.x,te.x,qe)+Ue*M*E,Ne=Ve.lerp(Y.z,te.z,qe)+Ge*M*E,ze=Ve.lerp(Y.y,te.y,qe)+.018*E;z.push(Ye+Ue*q,ze,Ne+Ge*q,Ye-Ue*q,ze,Ne-Ge*q)}O.push(He,He+2,He+1,He+1,He+2,He+3),fe=we+6}}const D=new $t;return D.setAttribute("position",new ct(z,3)),D.setIndex(O),D.computeVertexNormals(),sr.push(D),D};for(const g of o.roads??[]){const y=ys(g.pathKm);if(y.length<2)continue;const M=new mt(jn(y,g.profile.carriagewayWidthMetres),g.profile.paved?so:pi);M.renderOrder=3,mi.add(M);const z=(O,q)=>{const D=new mt(O,q);D.renderOrder=4,El.add(D)};g.class==="motorway"?(z(xs(y,.15,-g.profile.carriagewayWidthMetres*.25),vi),z(xs(y,.15,g.profile.carriagewayWidthMetres*.25),vi),z(jn(y,.14,-.16),io),z(jn(y,.14,.16),io)):g.class==="arterial"?(z(jn(y,.12,-.14),io),z(jn(y,.12,.14),io)):g.class==="collector"&&z(xs(y,.12,0),io)}mi.visible=!1,El.visible=!1,k.add(mi,El);const gi=(g,y,M)=>new Xe({color:g,roughness:.92,polygonOffset:!0,polygonOffsetFactor:y,polygonOffsetUnits:y,...M}),Ba={metresToScene:E,worldSizeKm:o.worldSizeKm,terrainHeightAt:Mt,layer:gi},Ta=Sx(o.railways??[],Ba);Ta.group.visible=!1,k.add(Ta.group);const Fn=Mx(o.railLines??[],Ba);k.add(Fn.group);const tn=o.airport?_x(o.airport,Ba):null;tn&&k.add(tn.group);const qn=Mt(ue.target.x,ue.target.z);ue.target.y=qn+Ft,G instanceof Jo&&(G.position.y=Math.max(G.position.y,ue.target.y+Ct)),ue.update();let bn=Number.POSITIVE_INFINITY,ir=Number.POSITIVE_INFINITY,yi=0;const rr=new In,fc=new cu,ca=new ot,kt=new ot,ht=new Lt,Ho=new ot(0,1,0),an=g=>g<=420?8:g<=900?12:g<=1800?20:g<=3600?36:80,hc=(g,y)=>{const M=Ve.clamp(g/E*.72*y,180,8e3),z=an(M),O=Math.hypot(ue.target.x-bn,ue.target.z-ir)/E,q=Math.abs(M-yi)/Math.max(1,yi);if(O<z*5&&q<.14)return;bn=ue.target.x,ir=ue.target.z,yi=M;const D=(bn+1.6)/E,H=(ir+1.6)/E,Y=Math.floor((D-M)/z),te=Math.ceil((D+M)/z),ie=Math.floor((H-M)/z),fe=Math.ceil((H+M)/z);let xe=0;const he=Gs[M<=320?0:1],we=new Array(he.length).fill(0);for(let _e=ie;_e<=fe&&xe<Xa;_e+=1)for(let Ce=Y;Ce<=te&&xe<Xa;Ce+=1){const He=ft(Ce,_e,31),qe=ft(Ce,_e,32),Oe=(Ce+.08+He*.84)*z,Le=(_e+.08+qe*.84)*z,je=Oe-D,Ue=Le-H;if(je*je+Ue*Ue>M*M)continue;const Ge=-1.6+Oe*E,Ye=-1.6+Le*E;if(Ge<=-1.6||Ge>=1.6||Ye<=-1.6||Ye>=1.6)continue;const Ne=En(mn,Ge,Ye)/255;if(En(Ja,Ge,Ye)/255>.12)continue;const Se=Ve.clamp((Ne-.18)*1.45,0,.96);if(ft(Ce,_e,33)>Se)continue;const Be=Math.max(0,En(Ke,Ge,Ye)-o.stats.minElevation)*E,et=.68+ft(Ce,_e,34)*.76,Fe=.72+ft(Ce,_e,35)*.58;fc.setFromAxisAngle(Ho,ft(Ce,_e,36)*Math.PI*2);const We=Math.floor(ft(Ce,_e,39)*he.length)%he.length;if(we[We]>=Xa)continue;kt.set(Ge,Be,Ye),ca.set(Fe,et,Fe),rr.compose(kt,fc,ca),he[We].setMatrixAt(we[We],rr);const Qe=.8+ft(Ce,_e,38)*.36,pt=(ft(Ce,_e,37)-.5)*.1;ht.setRGB(Qe*(1+pt),Qe,Qe*(1-pt)),he[We].setColorAt(we[We],ht),we[We]+=1,xe+=1}for(const _e of cl)_e.count=0;he.forEach((_e,Ce)=>{_e.count=we[Ce],_e.instanceMatrix.needsUpdate=!0,_e.instanceColor&&(_e.instanceColor.needsUpdate=!0),_e.count>0&&_e.computeBoundingSphere()})},ro=new Og(14869734,10130050,.4);k.add(ro);const cr=Ve.degToRad(l.sunAzimuth),xi=Ve.degToRad(l.sunElevation),yt=new x1(16773590,1.95);yt.color.r*=ye[0]/Me,yt.color.g*=ye[1]/Me,yt.color.b*=ye[2]/Me,yt.position.set(Math.sin(cr)*Math.cos(xi)*5,Math.sin(xi)*5,Math.cos(cr)*Math.cos(xi)*5),yt.castShadow=!0;const Lo=Number(new URLSearchParams(window.location.search).get("shadowmap"))||(ea?1024:4096);yt.shadow.mapSize.set(Lo,Lo),yt.shadow.camera.near=.001,yt.shadow.camera.far=12,yt.shadow.bias=-3e-4,yt.shadow.normalBias=.5*E,k.add(yt),k.add(yt.target);const ws=Ve.degToRad(l.windDirection),Rl=Ni(lp(o.waterHeightDataBase64),o.meshSize),Mn=Ni(Wl(o.waterMaskBase64),o.waterDataSize),co=Ni(Wl(o.waterKindBase64),o.waterDataSize),Gn=Ni(new Int8Array(Wl(o.flowDirectionBase64).buffer),o.waterDataSize,2),Vn=Ni(Wl(o.flowStrengthBase64),o.waterDataSize),nn=xx(E,{hash01:ft,forest:(g,y)=>En(mn,g,y),excluded:(g,y)=>En(Ja,g,y),water:(g,y)=>{const M=o.waterDataSize,z=Ve.clamp(Math.round((g+1.6)/3.2*(M-1)),0,M-1),O=Ve.clamp(Math.round((y+1.6)/3.2*(M-1)),0,M-1);return Mn[O*M+z]},height:(g,y)=>{const M=o.meshSize-1,z=Ve.clamp((g+1.6)/3.2*M,0,M-1e-6),O=Ve.clamp((y+1.6)/3.2*M,0,M-1e-6),q=Math.floor(z),D=Math.floor(O),H=z-q,Y=O-D,te=(we,_e)=>Math.max(0,Ke[_e*o.meshSize+we]-o.stats.minElevation)*E,ie=te(q,D),fe=te(q,D+1),xe=te(q+1,D+1),he=te(q+1,D);return H+Y<=1?ie+H*(he-ie)+Y*(fe-ie):xe+(1-H)*(fe-xe)+(1-Y)*(he-xe)},elevation01:(g,y)=>(En(Ke,g,y)-o.stats.minElevation)/Math.max(1,o.stats.maxElevation-o.stats.minElevation)});k.add(nn.group),r==="3d"&&k.add(ix({heights:Ke,meshSize:o.meshSize,minElevation:o.stats.minElevation,metresToScene:E,map:ia,waterHeights:Rl,waterMask:Mn,waterMaskSize:o.waterDataSize}));const wi=new Vc(3.2,3.2,o.meshSize-1,o.meshSize-1),ur=wi.attributes.position;for(let g=0;g<Rl.length;g+=1){const y=Math.max(0,Rl[g]-o.stats.minElevation);ur.setZ(g,y*E+E*.18)}ur.needsUpdate=!0;const Kn=new Uint8Array(Mn.length*4),jo=new Uint8Array(Mn.length*4),on=o.waterDataSize,ma=.18*255,bs=new Uint8Array(Mn),dc=new Uint8Array(co),d0=new Uint8Array(Vn);for(let g=0;g<on;g+=1)for(let y=0;y<on;y+=1){const M=g*on+y;if(Mn[M]===0||co[M]>ma)continue;const z=Math.round(Math.min(255,Mn[M]*1.5)*.9),O=Math.max(Vn[M],96);for(const[q,D]of[[1,0],[-1,0],[0,1],[0,-1]]){const H=y+q,Y=g+D;if(H<0||Y<0||H>=on||Y>=on)continue;const te=Y*on+H;Mn[te]===0&&z>bs[te]&&(bs[te]=z,dc[te]=co[M],d0[te]=O)}}for(let g=0;g<Mn.length;g+=1)Kn[g*4]=bs[g],Kn[g*4+1]=dc[g],Kn[g*4+2]=Math.max(d0[g],Vn[g]),Kn[g*4+3]=255,jo[g*4]=Math.round((Gn[g*2]/127*.5+.5)*255),jo[g*4+1]=Math.round((Gn[g*2+1]/127*.5+.5)*255),jo[g*4+2]=128,jo[g*4+3]=255;const Fo=new ha(Kn,o.waterDataSize,o.waterDataSize,Qn);Fo.minFilter=sa,Fo.magFilter=sa,Fo.wrapS=Ei,Fo.wrapT=Ei,Fo.flipY=!0,Fo.needsUpdate=!0;const qo=new ha(jo,o.waterDataSize,o.waterDataSize,Qn);qo.minFilter=sa,qo.magFilter=sa,qo.wrapS=Ei,qo.wrapT=Ei,qo.flipY=!0,qo.needsUpdate=!0;const Wt={...ol.clone(Bg.fog),uTime:{value:0},uMetresToScene:{value:E},uWind:{value:new Zt(Math.cos(ws),Math.sin(ws))},uSunDirection:{value:yt.position.clone().normalize()},uHydrologyMap:{value:Fo},uFlowMap:{value:qo}},fr=new Ra({vertexShader:Ax,fragmentShader:Ex,uniforms:Wt,fog:!0,transparent:!0,depthWrite:!1,polygonOffset:!0,polygonOffsetFactor:-1,polygonOffsetUnits:-2,side:it}),Go=new mt(wi,fr);Go.rotation.x=-Math.PI/2,Go.renderOrder=2,k.add(Go);const Nl=new Zt(Math.cos(ws),Math.sin(ws)),Vo={uTime:{value:0},uCoverage:{value:l.cloudCoverage/100},uWind:{value:Nl.clone().multiplyScalar(l.cloudSpeed*6e-4)},uSunColor:{value:new Lt(1,.91,.76)},uShadowMode:{value:0}},Dl=new Ra({vertexShader:sp,fragmentShader:ip,uniforms:Vo,transparent:!0,depthWrite:!1,side:it}),kl=new Vc(4.4,4.4,1,1),hr=new mt(kl,Dl);hr.rotation.x=-Math.PI/2;const mc=o.stats.maxElevation-o.stats.minElevation;hr.position.y=(mc+1800)*E,k.add(hr);{const g=new Set((new URLSearchParams(window.location.search).get("hide")??"").split(","));g.has("clouds")&&(hr.visible=!1),g.has("water")&&(Go.visible=!1),g.has("forest")&&(Ua.visible=!1)}const ju=new URLSearchParams(window.location.search).get("hide")?.split(",").includes("forest")??!1,bi={uTime:{value:0},uCoverage:{value:l.cloudCoverage/100},uWind:{value:Nl.clone().multiplyScalar(l.cloudSpeed*6e-4)},uSunColor:{value:new Lt(1,1,1)},uShadowMode:{value:1}},Ko=new Ra({vertexShader:sp,fragmentShader:ip,uniforms:bi,transparent:!0,depthWrite:!1,side:it,blending:Hg}),dr=new Vc(3.28,3.28,1,1),Po=new mt(dr,Ko);Po.rotation.x=-Math.PI/2,Po.position.y=(mc+35)*E,Po.renderOrder=1,Po.visible=r==="satellite",k.add(Po);const pc=()=>{const g=Math.max(1,P.clientWidth),y=Math.max(1,P.clientHeight),M=g/y;G instanceof Jo?G.aspect=M:(G.left=-1.7*M,G.right=1.7*M,G.top=1.7,G.bottom=-1.7),G.updateProjectionMatrix(),N.setSize(g,y,!1),F&&"setSize"in F&&F.setSize(g,y)},Ul=new ResizeObserver(pc);Ul.observe(P),pc();const vc=new Lg,Ol=new ot,Ha=new ot,Mi=new ot,mr=new ot().crossVectors(new ot(0,1,0),Z).normalize(),Yo=new ot().crossVectors(Z,mr).normalize();let ya=0,gc=0,pr=0;const xa={applied:!1,settled:0,frames:0,reported:!1,startedAt:performance.now()};let Ms=0,vr=0,Ss=!1;const Si=()=>{const g=vc.getDelta();ya+=g;const y=Math.sin(ya*.035+l.seed*.0017),M=.82+Math.sin(ya*.21+l.seed*.013)*.18,z=Ve.clamp(l.cloudCoverage/100+y*.11,0,1);Vo.uTime.value+=g,Vo.uCoverage.value=z,Vo.uWind.value.copy(Nl).multiplyScalar(l.cloudSpeed*6e-4*M),bi.uTime.value=Vo.uTime.value,bi.uCoverage.value=z,bi.uWind.value.copy(Vo.uWind.value),Wt.uTime.value+=g;const O=cr+ya*.0015,q=xi+Math.sin(ya*.012)*.035;yt.position.set(Math.sin(O)*Math.cos(q)*5,Math.sin(q)*5,Math.cos(O)*Math.cos(q)*5),yt.intensity=3.4*Me*(1-z*.28),Wt.uSunDirection.value.copy(Z);const D=A.current,H=T.current;if(H&&H.nonce!==pr){pr=H.nonce,nt?.active&&Ro(!1);const Ne=(H.xKm-st)*lt,ze=(H.yKm-st)*lt,Se=Mt(Ne,ze);if(ue.target.set(Ne,Se+Ft,ze),G instanceof Jo){const Be=H.spanKm*1e3*E/(2*Math.tan(Ve.degToRad(G.fov*.5))),et=G.position.clone().sub(ue.target);if(et.lengthSq()<1e-9&&et.set(.7,.55,.7),H.pitchDeg!==void 0){const Fe=Ve.degToRad(Math.min(89.5,H.pitchDeg)),We=Ve.degToRad(H.azimuthDeg??200);et.set(Math.cos(Fe)*Math.sin(We),Math.sin(Fe),Math.cos(Fe)*Math.cos(We))}G.position.copy(ue.target).add(et.setLength(Be))}else{const Be=G;Be.zoom=3.4/Math.max(1e-6,H.spanKm*1e3*E),Be.updateProjectionMatrix(),G.position.set(Ne,Se+5.2,ze+.001)}}if(D?.camera&&!xa.applied&&G instanceof Jo){xa.applied=!0;const Ne=Be=>{const et=D.camera;let Fe,We;if(et.city!==void 0){const Qe=o.modernCities?.[et.city]?.frame;if(!Qe)return null;const pt=Be[0]*E,xt=Be[2]*E,St=Math.cos(Qe.rotationRadians),Kt=Math.sin(Qe.rotationRadians);Fe=(Qe.origin.x_km-st)*lt+pt*St-xt*Kt,We=(Qe.origin.y_km-st)*lt+pt*Kt+xt*St}else Fe=(Be[0]-st)*lt,We=(Be[2]-st)*lt;return new ot(Fe,Mt(Fe,We)+Be[1]*E,We)},ze=Ne(D.camera.pos),Se=Ne(D.camera.target);if(ze&&Se){G.up.set(0,1,0),G.position.copy(ze),G.lookAt(Se),G.updateMatrixWorld(!0),ue.target.copy(Se);const Be=D.camera.mode??"orbit";Be==="orbit"?ue.update():nt&&(nt.active&&nt.exit(),nt.enter(Be==="walk"),ue.enabled=!1,cs())}}if(nt?.active?(nt.update(g),ue.target.copy(nt.groundTarget)):ue.update(),G instanceof Jo){ue.target.x=Ve.clamp(ue.target.x,-Je+tt,Je-tt),ue.target.z=Ve.clamp(ue.target.z,-Je+tt,Je-tt),ue.target.y=Mt(ue.target.x,ue.target.z)+Ft;const Ne=Mt(G.position.x,G.position.z);G.position.y<Ne+Ct&&(G.position.y=Ne+Ct);const ze=G.position.distanceTo(ue.target),Se=Ve.clamp(ze/300,.05*E,40*E),Be=30;(Math.abs(G.near-Se)/Se>.12||Math.abs(G.far-Be)/Be>.12)&&(G.near=Se,G.far=Be,G.updateProjectionMatrix())}else ue.target.x=Ve.clamp(ue.target.x,-Je+tt,Je-tt),ue.target.z=Ve.clamp(ue.target.z,-Je+tt,Je-tt),ue.target.y=Mt(ue.target.x,ue.target.z)+Ft;const Y=G instanceof xh?3.4/G.zoom:G.position.distanceTo(ue.target)*Math.tan(Ve.degToRad(G.fov*.5))*2;G.getWorldDirection(Ol);const te=G instanceof Jo?Math.min(3,1/Math.max(.34,Math.abs(Ol.y))):1,ie=Y*Pe,fe=Ve.clamp((Math.log10(Math.max(ie,1))-Math.log10(2e3))/(Math.log10(2e4)-Math.log10(2e3)),0,1);ue.zoomSpeed=1+fe*2;const xe=Jt(ie,3200,7200),he=yl(ie,3800,19e3),we=xe>.001;for(const Ne of cl)Ne.visible=we&&!ju;Dt(So,xe),Ua.visible=he>.001,Dt(vn,he),we&&hc(Y,te);const _e=Y/E*te,Ce=Jt(_e,380,2450),He=Jt(_e,230,760),qe=Ce>.001,Oe=He>.001;Rn.visible=qe,Dt(Li,Ce);for(const Ne of Vi)Ne.visible=Oe;for(const Ne of[_o,Fi,ul,Ys,To,Co,fl])Dt(Ne,He);(qe||Oe)&&Ki(Y,te),nn.setFade(Jt(_e,320,780)),nn.update(Y,te,ue.target.x,ue.target.z);const Le=Jt(ie,7500,18e3),je=Jt(ie,1800,5500),Ue=Jt(ie,9e3,26e3),Ge=Jt(ie,650,7500);mi.visible=Le>.001,Ta.group.visible=Le>.001,Fn.group.visible=Le<.999,El.visible=je>.001,ms.visible=!1,ni.visible=!1,hl.visible=!1,en.visible=!1,$r.visible=!1,zl.visible=!1,Al.visible=!1,Dt(so,Le),Dt(pi,Le),Dt(vi,je),Dt(io,je);for(const Ne of vl)Dt(Ne,Ue);Dt(Ln,Ue),Dt(Jr,Ue);for(const Ne of Object.values(Ji))Dt(Ne,Ge);Dt($i,Ge);for(const Ne of Object.values(Ma))Dt(Ne,Ge);Dt(ri,Ue),Dt(no,Ue),Dt(Cl,Ue),Dt(ar,Ue),Dt(oo,Ue),Dt(Bo,Ue);for(const Ne of tr)Dt(Ne,Ue);for(const Ne of ii)Dt(Ne,Ue);for(const Ne of Za)Dt(Ne,Ue);for(const Ne of Object.values(lo))Dt(Ne,Ue);if(Dt(Sa,Ue),C.uTime.value=ya,ve?.update(ya),On?.update(ya,G.position.distanceTo(ue.target)*Pe,G)&&(N.shadowMap.needsUpdate=!0),pe){const Ne=ie<1500&&!ke;pe.enabled!==Ne&&(pe.enabled=Ne)}if(Au(g),l0(),Du(ya),Hr){if(On){const Ne=On.lodStats();Ka("lodInstances",Ne.instances),Ka("lodHiddenStatics",Ne.hiddenStatics)}Ka("viewSpanM",ie),Ka("roam",nt?.active?nt.walking?2:1:0),Ka("camXm",G.position.x*Pe),Ka("camYm",G.position.y*Pe),Ka("camZm",G.position.z*Pe),Ka("groundYm",Mt(G.position.x,G.position.z)*Pe)}Q.position.copy(G.position),Q.scale.setScalar(Math.max(1e-6,G.far*.9/9e3)),C.uCameraHeight.value=Math.max(2,G.position.y*Pe),C.uCoverage.value=z;let Ye=Ve.clamp(Y*.85,40*E,1.5);if(Ha.copy(ue.target),nt?.active){const Ne=Math.max(0,G.position.y-Mt(G.position.x,G.position.z)),ze=Math.max(90*E,Ne*3);ze<Ye&&(Ye=ze,Mi.set(Ol.x,0,Ol.z),Mi.lengthSq()>1e-8&&Mi.normalize(),Ha.copy(G.position).addScaledVector(Mi,Ye*.62),Ha.y=Mt(Ha.x,Ha.z))}{const Ne=Ye*2/yt.shadow.mapSize.x,ze=Ha.dot(Z),Se=Math.round(Ha.dot(mr)/Ne)*Ne,Be=Math.round(Ha.dot(Yo)/Ne)*Ne;Ha.set(0,0,0).addScaledVector(Z,ze).addScaledVector(mr,Se).addScaledVector(Yo,Be),yt.shadow.normalBias=Math.max(.03*E,Ne*2.2)}if(yt.target.position.copy(Ha),yt.position.copy(Ha).addScaledVector(Z,Ye*2.5+.05),yt.shadow.camera.left=-Ye,yt.shadow.camera.right=Ye,yt.shadow.camera.top=Ye,yt.shadow.camera.bottom=-Ye,yt.shadow.camera.near=1e-4,yt.shadow.camera.far=Ye*6+.2,yt.shadow.bias=-(Ye*2/yt.shadow.mapSize.x)*2/yt.shadow.camera.far,yt.shadow.camera.updateProjectionMatrix(),dn.uSunViewDir.value.copy(Z).transformDirection(G.matrixWorldInverse),ee&&B){const Ne=(G.position.y-Mt(G.position.x,G.position.z))*Pe,ze=ee.update(!!nt?.active&&Ne<60&&r==="3d",G.position,18*E,.3*E,30,ya),Se=ze??B;k.environment!==Se&&(k.environment=Se,k.environmentIntensity=ze?1.15:1,ro.intensity=ze?.3:.4)}if(Ms+=1,Ms%(nt?.active?10:45)===1&&(N.shadowMap.needsUpdate=!0),K.begin(),F&&r==="3d"?F.render():N.render(k,G),K.end(),!Ss&&(vr+=1)>=3&&(Ss=!0,Mh()),D&&!xa.reported){xa.frames+=1;const Ne=T.current?.nonce??0,ze=(D.camera?xa.applied:!0)&&pr===Ne,Se=$s.reduce((Fe,We)=>Fe+(We?We.pending():0),0);xa.settled=ze&&Se===0?xa.settled+1:0;const Be=(performance.now()-xa.startedAt)/1e3,et=Be>(D.tileTimeoutSec??240);if(xa.settled>=(D.settleFrames??6)||et&&ze){xa.reported=!0;const Fe=$s.map(We=>We?We.summary():null);R.current?.({frames:xa.frames,waitedSec:Number(Be.toFixed(1)),timedOut:et,camera:{xm:G.position.x*Pe,ym:G.position.y*Pe,zm:G.position.z*Pe,groundYm:Mt(G.position.x,G.position.z)*Pe,roam:nt?.active?nt.walking?"walk":"fly":"orbit"},streamers:Fe,wholeCityMounted:!!On,render:{calls:N.info.render.calls,triangles:N.info.render.triangles,geometries:N.info.memory.geometries,textures:N.info.memory.textures},webgl2:N.capabilities.isWebGL2,composer:!!(F&&r==="3d")})}}if(Hr){const Ne=window;Ne.__SNAP__&&(Ne.__SNAPSHOT__=N.domElement.toDataURL("image/png"),Ne.__SNAP__=!1)}gc=requestAnimationFrame(Si)};return Si(),()=>{cancelAnimationFrame(gc),Ul.disconnect(),d.current=null,K.dispose(),window.removeEventListener("keydown",Pr),nt?.dispose(),$a?.root.remove(),e0(),Qr?.dispose(),On?.dispose();for(const g of Uo)g&&(k.remove(g.mesh),g.water&&k.remove(g.water),g.dispose());ue.dispose(),ia.dispose(),I.dispose(),na.dispose(),nn.dispose(),oa.dispose();for(const g of rl)g.dispose();Fr.dispose(),Li.dispose(),Nn.dispose(),la.dispose(),ga.dispose(),$n.dispose(),Ps.dispose(),Ic.dispose(),ji.dispose(),Fi.dispose(),ul.dispose(),Ys.dispose(),To.dispose(),Co.dispose(),fl.dispose(),_o.dispose();for(const g of dl)g.dispose();for(const g of $c)g.dispose();for(const g of vl)g.dispose();for(const g of ec.values())g.map?.dispose(),g.normalMap?.dispose(),g.dispose();for(const g of ml)g.dispose();ds.dispose(),Jr.dispose();for(const g of ac)g.dispose();for(const g of Object.values(Ma))g.dispose();for(const g of Oa)g.dispose();for(const g of tr)g.dispose();for(const g of lc)g.dispose();for(const g of ii)g.dispose();for(const g of sc)g.dispose();for(const g of Za)g.dispose();ri.dispose(),no.dispose(),Cl.dispose(),ar.dispose(),oo.dispose(),Bo.dispose();for(const g of Ii)g.dispose();$i.dispose();for(const g of Object.values(Ji))g.dispose();for(const g of c0)g.dispose();for(const g of or)g.dispose();for(const g of Object.values(lo))g.dispose();for(const g of wn)g.dispose();Sa.dispose();for(const g of sr)g.dispose();for(const g of[Ta,Fn,tn])if(g){for(const y of g.geometries)y.dispose();for(const y of g.materials)y.dispose();k.remove(g.group)}so.dispose(),pi.dispose(),vi.dispose(),io.dispose(),wi.dispose(),fr.dispose(),Fo.dispose(),qo.dispose(),kl.dispose(),Dl.dispose(),dr.dispose(),Ko.dispose(),ee?.dispose(),N.dispose(),ea&&N.forceContextLoss(),N.domElement.remove()}};return dt.useEffect(()=>{const P=m.current;if(P){S(null),yp();try{return j(P)}catch(k){console.error("[terrain3d] mount failed",k),P.replaceChildren(),Mh(),S(k instanceof Error?k.message:String(k));return}}},[o,r,l.cloudCoverage,l.cloudSpeed,l.haze,l.sunAzimuth,l.sunElevation,l.windDirection]),oe.jsx("div",{ref:m,className:"terrain-3d",children:L?oe.jsxs("div",{className:"mount-error",role:"alert",children:[oe.jsx("strong",{children:"3D 视图无法在此设备上启动"}),oe.jsx("span",{children:L}),oe.jsx("small",{children:"可切换到「动态卫星」或分析图层查看同一片地貌，或在设置中降低网格后重新生成。"})]}):null})}function Nx(o,l=!1){return window.__TAURI_INTERNALS__.transformCallback(o,l)}async function Lh(o,l={},r){return window.__TAURI_INTERNALS__.invoke(o,l,r)}const Dx=Object.freeze(Object.defineProperty({__proto__:null,invoke:Lh,transformCallback:Nx},Symbol.toStringTag,{value:"Module"})),Ah=()=>typeof window>"u"?{}:window;async function kx(){if(Ah().__terrainLabAutomation)return Ah().__terrainLabAutomation??null;try{return await Lh("automation_spec")??null}catch(o){return typeof window<"u"&&"__TAURI_INTERNALS__"in window&&console.error("[automation]",o),null}}function Jl(o,l={}){const r=Ah().__terrainLabEvent;if(r){r(o,l);return}Lh("automation_event",{event:o,detail:l}).catch(()=>{})}function Ux(){for(const o of["log","info","warn","error"]){const l=console[o].bind(console);console[o]=(...r)=>{l(...r),Jl("console",{level:o,text:r.map(c=>c instanceof Error?c.stack??c.message:typeof c=="string"?c:JSON.stringify(c)).join(" ").slice(0,2e3)})}}window.addEventListener("error",o=>Jl("console",{level:"uncaught",text:`${o.message} @ ${o.filename}:${o.lineno}`})),window.addEventListener("unhandledrejection",o=>Jl("console",{level:"unhandledrejection",text:String(o.reason)}))}const $l={arid:{name:"干旱高山",description:"裸岩、冲积扇与干涸河谷",rainfall:425,evaporation:975,windSpeed:11,windDirection:35},temperate:{name:"温带湿润",description:"森林、活跃河网与冲积平原",rainfall:1275,evaporation:600,windSpeed:7,windDirection:225},glacial:{name:"高寒冰川",description:"冰斗、雪线与冰川侵蚀谷",rainfall:750,evaporation:250,windSpeed:13,windDirection:285}},gh={mountainRange:{name:"山脉",description:"造山带与深切河谷"},hills:{name:"丘陵",description:"低缓山丘与谷地"},plains:{name:"平原",description:"低起伏与大型河网"},plateau:{name:"高原",description:"台地、陡崖与峡谷"},coastal:{name:"海岸",description:"大陆边缘与海湾"},archipelago:{name:"群岛",description:"岛链、海峡与浅海"}},yh={beijing:{name:"北京",description:"低层内城 · 东部商务区 · 宽街区",landform:"plains",preset:"temperate",rain:620,evaporation:790},shanghai:{name:"上海",description:"滨海平原 · 密集街巷 · 双中心",landform:"coastal",preset:"temperate",rain:1210,evaporation:760},chongqing:{name:"重庆",description:"河谷丘陵 · 坡地路网 · 多中心高层",landform:"hills",preset:"temperate",rain:1280,evaporation:700},kuitun:{name:"奎屯",description:"干旱平原 · 正交长街 · 低层为主",landform:"plains",preset:"arid",rain:235,evaporation:1100}};function Ox(o){const l=new Map;for(const c of o.buildings){if(!c.footprint.length||!["residential","commercial","mixedUse","civic"].includes(c.useType))continue;const{x_km:s,y_km:f}=c.footprint[0],h=Math.floor(s/.4)+","+Math.floor(f/.4),v=l.get(h)??{x:0,y:0,weight:0},m=Math.max(1,c.heightMetres)**1.5;v.x+=s*m,v.y+=f*m,v.weight+=m,l.set(h,v)}const r=Array.from(l.values()).sort((c,s)=>s.weight-c.weight)[0];return r?{xKm:r.x/r.weight,yKm:r.y/r.weight}:null}const Bx={cityProfile:"auto",seed:284735,preset:"temperate",landform:"mountainRange",gridSize:ea?256:512,worldSizeKm:80,rainfall:$l.temperate.rainfall,evaporation:$l.temperate.evaporation,windSpeed:$l.temperate.windSpeed,windDirection:$l.temperate.windDirection,sunAzimuth:220,sunElevation:31,haze:2.5,cloudCoverage:35,cloudSpeed:24},iu={discharge:"汇流量",lake:"湖泊",wetland:"湿地",floodplain:"洪泛区",basin:"流域",riverOrder:"河流级序",geology:"岩性分区",soilDepth:"土壤深度",landCover:"地表覆盖",travelCost:"通行成本",hazard:"灾害风险",settlementSuitability:"聚落适宜度",agriculturalSuitability:"农业适宜度",urbanLand:"城市占地",cultivatedLand:"耕作带",infrastructure:"聚落与道路"};function $o({label:o,value:l,min:r,max:c,step:s=1,unit:f="",onChange:h}){return oe.jsxs("label",{className:"control",children:[oe.jsxs("span",{children:[oe.jsx("b",{children:o}),oe.jsxs("output",{children:[l,f]})]}),oe.jsx("input",{type:"range",value:l,min:r,max:c,step:s,onChange:v=>h(Number(v.target.value))})]})}function Hx(){const[o,l]=dt.useState(Bx),[r,c]=dt.useState(null),[s,f]=dt.useState(!1),[h,v]=dt.useState("等待生成"),[m,d]=dt.useState(0),[x,b]=dt.useState(4096),[T,A]=dt.useState(null),[R,L]=dt.useState("3d"),[S,j]=dt.useState("discharge"),[P,k]=dt.useState(null),[_,$]=dt.useState(null),Z=dt.useRef(null),[le,W]=dt.useState(null),[J,ye]=dt.useState(null),[Me,G]=dt.useState(0),N=dt.useRef(!1);dt.useEffect(()=>{kx().then(I=>{I&&(Ux(),ye(I),I.config&&l(De=>({...De,...I.config})),G(1))})},[]),dt.useEffect(()=>{let I;return mp("terrain-progress",De=>{v(De.payload.stage),d(De.payload.progress)}).then(De=>{I=De}),()=>I?.()},[]),dt.useEffect(()=>{const I=De=>{!r||De.ctrlKey||De.altKey||De.metaKey||De.target?.matches("input, select, textarea")||(De.key.toLowerCase()==="s"&&L("satellite"),De.key==="3"&&L("3d"))};return window.addEventListener("keydown",I),()=>window.removeEventListener("keydown",I)},[r]);const se=dt.useMemo(()=>(o.worldSizeKm*1e3/o.gridSize).toFixed(1),[o.gridSize,o.worldSizeKm]),ne=dt.useMemo(()=>{if(!r?.modernCities?.length)return[];const I=r.modernCities.map((De,E)=>{let Pe=1/0,Je=-1/0,tt=1/0,Ct=-1/0;for(const na of De.nodes)Pe=Math.min(Pe,na.point.x_km),Je=Math.max(Je,na.point.x_km),tt=Math.min(tt,na.point.y_km),Ct=Math.max(Ct,na.point.y_km);Number.isFinite(Pe)||(Pe=Je=De.frame.origin.x_km),Number.isFinite(tt)||(tt=Ct=De.frame.origin.y_km);const Ft=(Pe+Je)/2,It=(tt+Ct)/2;return{label:E===0?"中心城":E<4?`镇区 ${E}`:`村庄 ${E-3}`,xKm:Ft,yKm:It,spanKm:E===0?6:E<4?3.5:1.6}});return[{label:"全域视角",xKm:o.worldSizeKm/2,yKm:o.worldSizeKm/2,spanKm:o.worldSizeKm*.55},...I]},[r,o.worldSizeKm]),[U,K]=dt.useState(null),[B,ee]=dt.useState(!1);dt.useEffect(()=>{if(_===null){K(null);return}let I=!1;return ee(!0),wp(_).catch(()=>a2(_)).then(De=>{I||K(De)}).catch(De=>{I||A(De.message)}).finally(()=>{I||ee(!1)}),()=>{I=!0}},[_]);const be=(I,De)=>{k({xKm:I.xKm,yKm:I.yKm,spanKm:I.spanKm,nonce:Date.now()}),De>=1&&L("3d")},C=(I,De)=>{l(E=>({...E,[I]:De}))},Q=I=>{const De=$l[I];l(E=>({...E,preset:I,rainfall:De.rainfall,evaporation:De.evaporation,windSpeed:De.windSpeed,windDirection:De.windDirection}))},me=I=>{if(I==="auto"){C("cityProfile","auto");return}const De=yh[I],E=$l[De.preset];l(Pe=>({...Pe,cityProfile:I,landform:De.landform,preset:De.preset,rainfall:De.rain,evaporation:De.evaporation,windSpeed:E.windSpeed,windDirection:E.windDirection}))},F=I=>C("landform",I),pe=()=>C("seed",Math.floor(Math.random()*2147483647)),ve=async()=>{f(!0),A(null),d(.02),v(ea?`初始化计算核心 · ${uu}`:"初始化原生计算核心");try{const I=await $g(o);c(I);const De=I.modernCities?.[0],E=De&&o.cityProfile&&o.cityProfile!=="auto"&&!J?Ox(De):null;k(E?{...E,spanKm:ea?1.7:.95,nonce:Date.now(),pitchDeg:26,azimuthDeg:155}:null),L("3d"),$(null),d(1),v(`完成 · ${(I.elapsedMs/1e3).toFixed(2)} 秒${ea?` · ${uu}`:""}`),W(null)}catch(I){A(String(I)),v("生成失败")}finally{f(!1)}};dt.useEffect(()=>{Me===1&&(G(2),Jl("generating",{config:o}),ve().then(()=>Jl("generated",{})))},[Me]),dt.useEffect(()=>{if(!J||!r||N.current)return;N.current=!0,J.view==="satellite"?L("satellite"):J.view==="analysis"&&(j(J.layer??"discharge"),L("analysis"));const I=J.focus;if(I){const De=ne[I.option];De&&k({xKm:De.xKm,yKm:De.yKm,spanKm:I.spanKm??De.spanKm,nonce:Date.now(),pitchDeg:I.pitchDeg,azimuthDeg:I.azimuthDeg})}(J.view==="satellite"||J.view==="analysis")&&window.setTimeout(()=>Jl("ready",{view:J.view}),4e3)},[J,r]),dt.useEffect(()=>{T&&J&&Jl("error",{error:T})},[T,J]);const Ee=async()=>{const I=await bh({title:"导出卫星正射影像",defaultPath:`wind-water-${o.preset}-${o.seed}-${x}.png`,filters:[{name:"PNG image",extensions:["png"]}]});if(I){f(!0),A(null),v(`渲染 ${x} × ${x} 影像`),d(.02);try{await n2(o,I,x),d(1),v(`已导出 · ${I}`)}catch(De){A(String(De)),v("导出失败")}finally{f(!1)}}},ke=async()=>{const I=await bh({title:"保存地貌项目",defaultPath:`wind-water-${o.seed}.fwl`,filters:[{name:"Wind & Water project",extensions:["fwl"]}]});if(I)try{await o2({schemaVersion:1,name:`Terrain ${o.seed}`,config:o},I),v(`项目已保存 · ${I}`),A(null)}catch(De){A(String(De))}},ue=async()=>{const I=await vp({title:"打开地貌项目",multiple:!1,directory:!1,filters:[{name:"Wind & Water project",extensions:["fwl"]}]});if(I)try{const De=await l2(I);l(De.config),c(null),v(`已打开 · ${De.name}`),A(null)}catch(De){A(String(De))}},Ke=async()=>{Z.current&&(document.fullscreenElement?await document.exitFullscreen():await Z.current.requestFullscreen())};return oe.jsxs("main",{className:"app-shell",children:[oe.jsxs("header",{className:"topbar",children:[oe.jsxs("div",{className:"brand",children:[oe.jsx("span",{className:"brand-mark",children:"W/W"}),oe.jsxs("div",{children:[oe.jsx("h1",{children:"风与水"}),oe.jsx("p",{children:"无限地貌实验室 · Desktop Alpha"})]})]}),oe.jsxs("div",{className:"top-actions",children:[oe.jsxs("span",{className:"engine-badge",children:[oe.jsx("i",{})," ",ns()?"RUST NATIVE":"RUST · WASM"]}),oe.jsx("button",{className:"ghost",onClick:ue,disabled:s,children:"打开"}),oe.jsx("button",{className:"ghost",onClick:ke,disabled:s,children:"保存"}),oe.jsx("button",{className:"ghost",onClick:pe,disabled:s,children:"随机种子"}),oe.jsx("button",{className:"sheet-toggle",onClick:()=>W(le==="left"?null:"left"),children:"参数"}),oe.jsx("button",{className:"sheet-toggle",onClick:()=>W(le==="right"?null:"right"),children:"光照"}),oe.jsx("button",{className:"primary",onClick:ve,disabled:s,children:s?"计算中…":"生成地貌"})]})]}),oe.jsxs("section",{className:"workspace",children:[oe.jsxs("aside",{className:`sidebar left-panel${le==="left"?" sheet-open":""}`,children:[oe.jsxs("section",{className:"city-profile",children:[oe.jsxs("div",{className:"section-title",children:[oe.jsx("span",{children:"城市风格"}),oe.jsx("em",{children:"生成预设"})]}),oe.jsx("div",{className:"city-choices",children:["auto","beijing","shanghai","chongqing","kuitun"].map(I=>oe.jsx("button",{disabled:s,"aria-pressed":(o.cityProfile??"auto")===I,onClick:()=>me(I),children:I==="auto"?"自动":yh[I].name},I))}),oe.jsx("small",{children:o.cityProfile&&o.cityProfile!=="auto"?yh[o.cityProfile].description+"。生成后进入中心城区。":"按地形生成城镇。选择城市会同步设置地貌和气候，可再调整。"})]}),oe.jsxs("section",{children:[oe.jsxs("div",{className:"section-title",children:[oe.jsx("span",{children:"地貌骨架"}),oe.jsx("em",{children:"01"})]}),oe.jsx("div",{className:"landform-grid",children:Object.keys(gh).map(I=>oe.jsxs("button",{className:`landform-card ${o.landform===I?"active":""}`,onClick:()=>F(I),disabled:s,children:[oe.jsx("strong",{children:gh[I].name}),oe.jsx("small",{children:gh[I].description})]},I))})]}),oe.jsxs("section",{children:[oe.jsxs("div",{className:"section-title",children:[oe.jsx("span",{children:"气候环境"}),oe.jsx("em",{children:"02"})]}),oe.jsx("div",{className:"preset-grid",children:Object.keys($l).map(I=>oe.jsxs("button",{className:`preset-card ${o.preset===I?"active":""}`,onClick:()=>Q(I),disabled:s,children:[oe.jsx("strong",{children:I==="arid"&&o.landform==="plains"?"干旱内陆":$l[I].name}),oe.jsx("small",{children:$l[I].description})]},I))})]}),oe.jsxs("section",{children:[oe.jsxs("div",{className:"section-title",children:[oe.jsx("span",{children:"计算域"}),oe.jsx("em",{children:"03"})]}),oe.jsxs("label",{className:"select-control",children:[oe.jsx("span",{children:"模拟网格"}),oe.jsxs("select",{value:o.gridSize,onChange:I=>C("gridSize",Number(I.target.value)),disabled:s,children:[ea?oe.jsx("option",{value:256,children:"256² · 手机"}):null,oe.jsx("option",{value:512,children:"512² · 快速"}),ea?null:oe.jsxs(oe.Fragment,{children:[oe.jsx("option",{value:1024,children:"1024² · 精细"}),oe.jsx("option",{value:2048,children:"2048² · 专业"})]})]})]}),oe.jsx($o,{label:"区域尺度",value:o.worldSizeKm,min:20,max:160,step:10,unit:" km",onChange:I=>C("worldSizeKm",I)}),oe.jsxs("div",{className:"domain-note",children:[oe.jsx("span",{children:"物理分辨率"}),oe.jsxs("b",{children:[se," m/cell"]})]}),oe.jsxs("label",{className:"seed-input",children:[oe.jsx("span",{children:"随机种子"}),oe.jsx("input",{type:"number",value:o.seed,onChange:I=>C("seed",Number(I.target.value)),disabled:s})]})]}),oe.jsxs("section",{children:[oe.jsxs("div",{className:"section-title",children:[oe.jsx("span",{children:"水文与气候"}),oe.jsx("em",{children:"04"})]}),oe.jsx($o,{label:"年降水",value:o.rainfall,min:100,max:2e3,step:25,unit:" mm",onChange:I=>C("rainfall",I)}),oe.jsx($o,{label:"蒸散量",value:o.evaporation,min:0,max:1600,step:25,unit:" mm",onChange:I=>C("evaporation",I)}),oe.jsx($o,{label:"风速",value:o.windSpeed,min:0,max:30,step:.5,unit:" m/s",onChange:I=>C("windSpeed",I)}),oe.jsx($o,{label:"风向",value:o.windDirection,min:0,max:359,unit:"°",onChange:I=>C("windDirection",I)})]})]}),oe.jsxs("section",{className:"viewport",ref:Z,children:[r?R==="analysis"?oe.jsx("img",{className:"terrain-preview",src:r.analysisPreviews[S],alt:`${iu[S]}分析图层`}):oe.jsx(Rx,{result:r,config:o,cameraMode:R,cityFocus:P,cityScene:U,shot:J&&(!J.focus||P)?J:null,onShotReady:I=>{Jl("ready",I),J?.exitAfterReadyMs!==void 0&&window.setTimeout(()=>Jl("exit"),J.exitAfterReadyMs)},onNeedCity:I=>{$(I===null?null:De=>De===I?De:I)}}):oe.jsxs("div",{className:"empty-state",children:[oe.jsx("div",{className:"contour-art"}),oe.jsx("span",{children:"80 × 80 KM SYNTHETIC EARTH"}),oe.jsx("h2",{children:"创造一片不存在，却足够真实的土地"}),oe.jsx("p",{children:"原生 Rust 地貌演化 · 河网推演 · 多尺度卫星辐射合成"}),oe.jsx("button",{className:"primary large",onClick:ve,children:"生成第一片地貌"})]}),r&&oe.jsxs("div",{className:"view-switcher",children:[oe.jsxs(oe.Fragment,{children:[oe.jsx("button",{className:R==="3d"?"active":"",onClick:()=>L("3d"),children:"3D 地形"}),oe.jsx("button",{className:R==="satellite"?"active":"",onClick:()=>L("satellite"),children:"动态卫星"}),oe.jsxs("select",{className:R==="analysis"?"active":"",value:S,onChange:I=>{j(I.target.value),L("analysis")},children:[oe.jsx("option",{disabled:!0,children:"分析图层"}),Object.keys(iu).map(I=>oe.jsx("option",{value:I,children:iu[I]},I))]}),oe.jsxs("select",{value:"",className:"city-jump",onChange:I=>{const De=Number(I.target.value),E=ne[De];E&&be(E,De)},children:[oe.jsx("option",{disabled:!0,value:"",children:"跳转城市"}),ne.map((I,De)=>oe.jsx("option",{value:De,children:I.label},I.label))]})]}),oe.jsx("button",{onClick:Ke,children:"全屏"})]}),ea&&oe.jsxs("div",{className:"light-notice",children:[uu,Ls?" · 安全模式":""]}),oe.jsxs("div",{className:"viewport-meta",children:[oe.jsx("span",{children:R==="3d"?"3D TERRAIN · VERTICAL 1:1 · LIVE WEATHER":R==="analysis"?`SEMANTIC LAYER · ${iu[S]}`:"LIVE ORTHOGRAPHIC · SAME WORLD · SAME TIME"}),oe.jsx("span",{children:B?"正在加载城市细节…":U&&_!==null?`${ne[_+1]?.label??"城市"} · 米制细节已载入`:`${o.worldSizeKm} KM / ${o.gridSize} PX`})]}),s&&oe.jsxs("div",{className:"progress-overlay",children:[oe.jsxs("div",{children:[oe.jsx("span",{children:h}),oe.jsxs("b",{children:[Math.round(m*100),"%"]})]}),oe.jsx("progress",{value:m,max:1})]})]}),oe.jsxs("aside",{className:`sidebar right-panel${le==="right"?" sheet-open":""}`,children:[oe.jsxs("section",{children:[oe.jsxs("div",{className:"section-title",children:[oe.jsx("span",{children:"光照与大气"}),oe.jsx("em",{children:"04"})]}),oe.jsx($o,{label:"太阳方位",value:o.sunAzimuth,min:0,max:359,unit:"°",onChange:I=>C("sunAzimuth",I)}),oe.jsx($o,{label:"太阳高度",value:o.sunElevation,min:5,max:80,unit:"°",onChange:I=>C("sunElevation",I)}),oe.jsx($o,{label:"大气霾度",value:o.haze,min:0,max:10,step:.5,onChange:I=>C("haze",I)}),oe.jsx($o,{label:"云层覆盖",value:o.cloudCoverage,min:0,max:100,unit:"%",onChange:I=>C("cloudCoverage",I)}),oe.jsx($o,{label:"云层速度",value:o.cloudSpeed,min:0,max:90,onChange:I=>C("cloudSpeed",I)})]}),oe.jsxs("section",{children:[oe.jsxs("div",{className:"section-title",children:[oe.jsx("span",{children:"区域诊断"}),oe.jsx("em",{children:"05"})]}),r?oe.jsxs("div",{className:"stats-grid",children:[oe.jsxs("div",{children:[oe.jsx("span",{children:"高程范围"}),oe.jsxs("b",{children:[r.stats.minElevation.toFixed(0),"–",r.stats.maxElevation.toFixed(0)," m"]})]}),oe.jsxs("div",{children:[oe.jsx("span",{children:"平均高程"}),oe.jsxs("b",{children:[r.stats.meanElevation.toFixed(0)," m"]})]}),oe.jsxs("div",{children:[oe.jsx("span",{children:"平均坡度"}),oe.jsxs("b",{children:[r.stats.meanSlope.toFixed(1),"°"]})]}),oe.jsxs("div",{children:[oe.jsx("span",{children:"森林覆盖"}),oe.jsxs("b",{children:[(r.stats.forestCoverage*100).toFixed(1),"%"]})]}),oe.jsxs("div",{children:[oe.jsx("span",{children:"水体覆盖"}),oe.jsxs("b",{children:[(r.stats.waterCoverage*100).toFixed(1),"%"]})]}),oe.jsxs("div",{children:[oe.jsx("span",{children:"积雪覆盖"}),oe.jsxs("b",{children:[(r.stats.snowCoverage*100).toFixed(1),"%"]})]}),oe.jsxs("div",{children:[oe.jsx("span",{children:"候选聚落"}),oe.jsx("b",{children:r.infrastructureSummary.settlements})]}),oe.jsxs("div",{children:[oe.jsx("span",{children:"道路连接"}),oe.jsx("b",{children:r.infrastructureSummary.roads})]}),oe.jsxs("div",{children:[oe.jsx("span",{children:"桥梁 / 隧道"}),oe.jsxs("b",{children:[r.infrastructureSummary.bridges," / ",r.infrastructureSummary.tunnels]})]})]}):oe.jsx("p",{className:"muted-copy",children:"生成后显示地形、水文与地表覆盖统计。"})]}),oe.jsxs("section",{className:"export-section",children:[oe.jsxs("div",{className:"section-title",children:[oe.jsx("span",{children:"卫星影像导出"}),oe.jsx("em",{children:"06"})]}),oe.jsxs("label",{className:"select-control",children:[oe.jsx("span",{children:"输出尺寸"}),oe.jsxs("select",{value:x,onChange:I=>b(Number(I.target.value)),disabled:s,children:[oe.jsx("option",{value:2048,children:"2048 × 2048"}),oe.jsx("option",{value:4096,children:"4096 × 4096"}),oe.jsx("option",{value:8192,children:"8192 × 8192"})]})]}),oe.jsxs("button",{className:"export-button",onClick:Ee,disabled:s||!r,children:[oe.jsx("span",{children:"导出 PNG"}),oe.jsx("small",{children:"正射自然色 · 无水印"})]}),oe.jsx("p",{className:"fine-print",children:"采用原生多线程重采样与亚像素材质细节，高分辨率导出不会阻塞界面。"})]})]})]}),oe.jsxs("footer",{className:"statusbar",children:[oe.jsxs("span",{className:T?"error":"",children:[T??h,Ls?" · 上次 3D 视图被系统终止，已启用安全模式（?safe=0 恢复）":""]}),oe.jsx("span",{children:"CORE 0.1 · LOCAL ONLY · NO TELEMETRY"})]})]})}Xg.createRoot(document.getElementById("root")).render(oe.jsx(dt.StrictMode,{children:oe.jsx(Hx,{})}));export{Lh as i,Nx as t};
