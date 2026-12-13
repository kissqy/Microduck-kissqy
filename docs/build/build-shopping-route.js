export function configureShopping(data,prepared=new Set()){
 const extras=(data.optional || []).filter(item=>item.includeWhenChecked && prepared.has(item.id));
 const selected=new Set(extras.map(item=>item.id));
 const defaults=[...data.boards,...data.items];
 const included=new Set(defaults.filter(item=>selected.has(item.purchaseAlternative?.itemId)).map(item=>item.id));
 const items=[...defaults.filter(item=>!included.has(item.id)),...extras];
 const required=[...items,...data.unpriced,...(data.printingEdition?[data.printingEdition]:[])];
 const priced=items.filter(item=>Number.isFinite(item.subtotalCents));
 return {required,priced,included,total:priced.reduce((sum,item)=>sum+item.subtotalCents,0)};
}


