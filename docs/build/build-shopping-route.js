export function configureShopping(data,prepared=new Set()){
 const extras=(data.optional || []).filter(item=>item.includeWhenChecked && prepared.has(item.id));
 const selected=new Set(extras.map(item=>item.id));
 const included=new Set(data.items.filter(item=>selected.has(item.purchaseAlternative?.itemId)).map(item=>item.id));
 const items=data.items.filter(item=>!included.has(item.id));
 const required=[...data.boards,...items,...extras,...data.unpriced,...(data.printingEdition?[data.printingEdition]:[])];
 const priced=[...data.boards,...items,...extras].filter(item=>Number.isFinite(item.subtotalCents));
 return {required,priced,included,total:priced.reduce((sum,item)=>sum+item.subtotalCents,0)};
}


