const duenoPk = pg.wallet.publicKey;
const idBytes = (n: number) => new BN(n).toArrayLike(Buffer, "le", 8);

const [tienda] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("tienda"), duenoPk.toBuffer()],
  pg.PROGRAM_ID
);
const [producto] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("producto"), tienda.toBuffer(), idBytes(0)],
  pg.PROGRAM_ID
);

// Crear tienda solo si no existe
if (!(await pg.connection.getAccountInfo(tienda))) {
  await pg.program.methods
    .crearTienda("Tienda Chingona")
    .accounts({
      tienda,
      dueno: duenoPk,
      systemProgram: web3.SystemProgram.programId,
    })
    .rpc();
  console.log("Tienda creada");
} else {
  console.log("La tienda ya existe");
}

// Agregar producto solo si no existe
if (!(await pg.connection.getAccountInfo(producto))) {
  await pg.program.methods
    .agregarProducto("Taco de suadero", new BN(10_000_000), new BN(10))
    .accounts({
      tienda,
      producto,
      dueno: duenoPk,
      systemProgram: web3.SystemProgram.programId,
    })
    .rpc();
  console.log("Producto agregado");
} else {
  console.log("El producto ya existe");
}

const antes = await pg.program.account.producto.fetch(producto);
console.log("Stock antes:", antes.stock.toString());

// Comprar 1 (tu wallet es dueño y comprador, solo para probar)
await pg.program.methods
  .comprar(new BN(1))
  .accounts({
    tienda,
    producto,
    comprador: duenoPk,
    dueno: duenoPk,
    systemProgram: web3.SystemProgram.programId,
  })
  .rpc();

const despues = await pg.program.account.producto.fetch(producto);
console.log("Stock despues:", despues.stock.toString());
