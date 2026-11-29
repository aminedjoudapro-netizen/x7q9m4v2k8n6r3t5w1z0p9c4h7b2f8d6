import {button,el,sectionHead} from "./elements.js";
export function cleanupPanel({lang,invoke,features}) {
  if (!features.includes("optimization.cleanup")) return null;
  const fr=lang==="fr";
  const output=el("div",{role:"status"});
  const preview=button(fr?"Analyser les doublons":"Preview duplicates","diagnostic",async()=>{
    preview.disabled=true;
    try {
      const {items}=await invoke("cleanup_staging",{});
      output.replaceChildren();
      if(!items.length) output.append(fr?"Aucune copie temporaire identique à un rapport vérifié.":"No staging copy matches a verified report.");
      for(const item of items){
        const row=el("div",{className:"preference-row"},item.file+".pending · "+item.bytes.toLocaleString(lang)+(fr?" octets":" bytes"));
        const remove=button(fr?"Supprimer cette copie":"Remove this copy","check",async()=>{
          remove.disabled=true;
          try {
            const result=await invoke("cleanup_staging",{file:item.file,hash:item.hash,confirmed:true});
            row.textContent=item.file+".pending · "+(fr?"Suppression vérifiée":"Removal verified")+" · "+result.bytes.toLocaleString(lang)+(fr?" octets":" bytes");
          } catch {row.textContent=fr?"Échec ou aperçu périmé. Relancez l’analyse.":"Removal failed or preview expired. Preview again.";}
        });
        row.append(remove);output.append(row);
      }
    } catch {output.textContent=fr?"Impossible d’analyser le stockage local.":"Local storage could not be checked.";}
    finally {preview.disabled=false;}
  });
  return el("section",{className:"card panel"},sectionHead(fr?"Nettoyage du stockage SystemWorks":"SystemWorks storage cleanup",null),
    el("p",{},fr?"Seules les copies temporaires identiques à un historique vérifié sont proposées. Le rapport original est conservé.":"Only staging copies identical to a verified history file are offered. The original report is retained."),preview,output);
}

