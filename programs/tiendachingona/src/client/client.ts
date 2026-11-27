const [tienda] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("tienda"), pg.wallet.publicKey.toBuffer()],
  pg.PROGRAM_ID
);
const [producto] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("producto"), tienda.toBuffer(), new BN(0).toArrayLike(Buffer, "le", 8)],
  pg.PROGRAM_ID
);
const p = await pg.program.account.producto.fetch(producto);
console.log("Stock actual:", p.stock.toString());
