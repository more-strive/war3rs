
void FUN_6f4118f0(undefined4 param_1)

{
  int in_ECX;
  int iVar1;
  undefined4 *puVar2;
  
  FUN_6f4110f0(param_1);
  FUN_6f0527d0();
  FUN_6f0527d0();
  FUN_6f04e1d0(*(undefined4 *)(in_ECX + 0x9c));
  iVar1 = *(int *)(in_ECX + 0xa0);
  FUN_6f04e1d0(iVar1);
  if (iVar1 != 0) {
    puVar2 = (undefined4 *)(in_ECX + 0xa4);
    do {
      FUN_6f04e1d0(*puVar2);
      puVar2 = puVar2 + 1;
      iVar1 = iVar1 + -1;
    } while (iVar1 != 0);
  }
  iVar1 = *(int *)(in_ECX + 0xc0);
  FUN_6f04e1d0(iVar1);
  if (iVar1 != 0) {
    puVar2 = (undefined4 *)(in_ECX + 0xcc);
    do {
      FUN_6f04e1d0(puVar2[-2]);
      FUN_6f04e1d0(puVar2[-1]);
      FUN_6f04e170(*puVar2);
      puVar2 = puVar2 + 3;
      iVar1 = iVar1 + -1;
    } while (iVar1 != 0);
  }
  iVar1 = *(int *)(in_ECX + 0x118);
  FUN_6f04e1d0(iVar1);
  if (iVar1 != 0) {
    puVar2 = (undefined4 *)(in_ECX + 0x11c);
    do {
      FUN_6f04e1d0(*puVar2);
      puVar2 = puVar2 + 1;
      iVar1 = iVar1 + -1;
    } while (iVar1 != 0);
  }
  return;
}

