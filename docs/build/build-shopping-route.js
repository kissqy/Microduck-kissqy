/** The main checklist always includes all assembled boards. */
export function configureShopping(data){
 const required=[...data.boards,...data.items,...data.unpriced,...(data.printingEdition?[data.printingEdition]:[])];
 const priced=[...data.boards,...data.items].filter(item=>Number.isFinite(item.subtotalCents));
 return {required,priced,total:priced.reduce((sum,item)=>sum+item.subtotalCents,0)};
}


