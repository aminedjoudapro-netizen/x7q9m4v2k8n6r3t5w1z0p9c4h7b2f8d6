import { expect, localizedReport, test } from "./fixtures.mjs";
test("repair plan identifies affected services and cancellation sends no command", async ({page,openSystemWorks}) => {
  await openSystemWorks({language:"en",account:{plan:"Standard",features:["repairs.services"]},
    recovery:{state:"healthy",can_repair:false},reports:[{...localizedReport,diagnostics:{
      ...localizedReport.diagnostics,service_plan:{items:[{service:"BITS",exit:5},{service:"wuauserv",exit:2}],unavailable:[]}
    }}]});
  await page.getByRole("button",{name:"Review services",exact:true}).click();
  const submit = page.getByRole("button",{name:"Repair selected services"});
  await expect(submit).toBeDisabled();
  await page.getByRole("checkbox",{name:/BITS/}).check();
  await page.getByRole("checkbox",{name:/wuauserv/}).check();
  await submit.click();
  await expect(page.getByRole("dialog")).toContainText("BITS → wuauserv");
  await page.keyboard.press("Control+k");
  await expect(page.getByRole("dialog")).toHaveCount(1);
  await expect(page.getByRole("dialog", { name: "Windows maintenance services" })).toBeVisible();
  await page.getByRole("button",{name:"Cancel",exact:true}).click();
  expect(await page.evaluate(()=>window.testIpcCalls.filter(r=>r.command==="service_repair"))).toEqual([]);
});

