import {button,el,sectionHead} from "./elements.js";

import { servicePlan } from "./reports.js";

export function serviceRepairPanel({lang,features,invoke,report,show}) {
  const fr=lang==="fr";
  const evidence=servicePlan(report);
  if(!evidence) return null;
  const region=el("div",{role:"status","aria-live":"polite"});
  const heading=fr?"Services de maintenance Windows":"Windows maintenance services";
  const wrap=el("section",{className:"card panel"},sectionHead(heading,null));
  if(!evidence.items.length) {
    wrap.append(el("p",{},evidence.incomplete
      ? (fr?"Contrôle incomplet. Aucun démarrage proposé.":"Check incomplete. No start proposed.")
      : (fr?"Aucun service automatique arrêté avec une erreur.":"No automatic service stopped with an error.")));
    return wrap;
  }
  if (evidence.incomplete) wrap.append(el("p", {}, fr ? "Certains services n’ont pas pu être vérifiés." : "Some services could not be checked."));
  const entitled = features.includes("repairs.services");
  const rows=evidence.items.map(item=>{
    const input=entitled ? el("input",{type:"checkbox"}) : null;
    return {item,input,row:el(entitled ? "label" : "p",{className:"preference-row"},input,item.service+" · "+
      (fr?"arrêté, code Windows ":"stopped, Windows code ")+item.exit)};
  });
  wrap.append(el("p",{},fr?"Le démarrage peut reprendre des transferts ou des mises à jour. Il exige le droit Windows de démarrer le service. La configuration reste intacte. Aucun redémarrage prévu. Les transferts repris ne sont pas annulables.":"Starting a service may resume transfers or updates. Windows service-start permission is required. Configuration is preserved. No reboot expected. Resumed transfers cannot be rolled back."));
  if(!entitled){
    wrap.append(...rows.map(row => row.row));
    wrap.append(button(fr?"Voir les abonnements":"View subscriptions","arrow",()=>show("subscriptions")));
    return wrap;
  }
  const modal=el("dialog",{className:"dialog","aria-labelledby":"service-confirm-title"});
  const run=button(fr?"Réparer la sélection":"Repair selected services","shield",()=>{
    const selected=rows.filter(row=>row.input.checked);
    const confirm=button(fr?"Confirmer le démarrage":"Confirm start","check",async()=>{
      modal.close();run.disabled=true;rows.forEach(row=>row.input.disabled=true);
      region.replaceChildren();
      for(const {item} of selected){
        if (!region.isConnected) break;
        const line=el("p",{},item.service+" · "+(fr?"Vérification et démarrage…":"Checking and starting…"));
        region.append(line);
        try {
          const r=await invoke("service_repair",{service:item.service,exit:item.exit,confirmed:true});
          const labels=fr?{verified:"En fonctionnement vérifié",changed:"État changé, action ignorée",unverified:"Démarrage non vérifié",failed:"Échec"}:
            {verified:"Verified running",changed:"State changed, skipped",unverified:"Start unverified",failed:"Failed"};
          line.textContent=item.service+" · "+labels[r.state]+(Number.isInteger(r.code)?" ("+r.code+")":"");
          if(r.state!=="verified") break;
        } catch {line.textContent=item.service+" · "+(fr?"Intervention interrompue":"Intervention interrupted");break;}
      }
      region.append(el("p",{},fr?"Relancez une analyse pour actualiser le plan.":"Run a new scan to refresh the plan."));
    },{kind:"primary"});
    modal.replaceChildren(el("h2",{id:"service-confirm-title"},heading),el("p",{},selected.map(row=>row.item.service).join(" → ")),
      el("p",{},fr?"Chaque état est revérifié avant et après le démarrage. Le plan s’arrête au premier échec.":"Each state is checked before and after starting. The plan stops at the first failure."),
      el("div",{className:"dialog-actions"},button(fr?"Annuler":"Cancel","close",()=>modal.close(),{autofocus:true}),confirm));
    modal.showModal();
  },{disabled:true,kind:"primary"});
  for(const row of rows){row.input.addEventListener("change",()=>{run.disabled=!rows.some(entry=>entry.input.checked);});wrap.append(row.row);}
  wrap.append(run,modal,region);
  return wrap;
}

