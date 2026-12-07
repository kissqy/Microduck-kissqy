export function configureShopping(data,prepared=new Set()){
 const extras=(data.optional || []).filter(item=>item.includeWhenChecked && prepared.has(item.id));
 const required=[...data.boards,...data.items,...extras,...data.unpriced,...(data.printingEdition?[data.printingEdition]:[])];
 const priced=[...data.boards,...data.items,...extras].filter(item=>Number.isFinite(item.subtotalCents));
 return {required,priced,total:priced.reduce((sum,item)=>sum+item.subtotalCents,0)};
}


