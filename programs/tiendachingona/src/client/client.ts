const duenoPk = pg.wallet.publicKey;

const [tienda] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("tienda"), duenoPk.toBuffer()],
  pg.PROGRAM_ID
);

const idBytes = (n: number) => new BN(n).toArrayLike(Buffer, "le", 8);

// 1) Crear tienda
await pg.program.methods
  .crearTienda("Tienda Chingona")
  .accounts({
    tienda,
    dueno: duenoPk,
    systemProgram: web3.SystemProgram.programId,
  })
  .rpc();

// 2) Agregar producto #0 (precio 0.01 SOL, stock 10)
const [producto] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("producto"), tienda.toBuffer(), idBytes(0)],
  pg.PROGRAM_ID
);

await pg.program.methods
  .agregarProducto("Taco de suadero", new BN(10_000_000), new BN(10))
  .accounts({
    tienda,
    producto,
    dueno: duenoPk,
    systemProgram: web3.SystemProgram.programId,
  })
  .rpc();

// 3) Comprar 2 (aquí tu wallet es dueño y comprador, solo para probar)
await pg.program.methods
  .comprar(new BN(2))
  .accounts({
    tienda,
    producto,
    comprador: duenoPk,
    dueno: duenoPk,
    systemProgram: web3.SystemProgram.programId,
  })
  .rpc();

const p = await pg.program.account.producto.fetch(producto);
console.log("Stock restante:", p.stock.toString()); // 8
