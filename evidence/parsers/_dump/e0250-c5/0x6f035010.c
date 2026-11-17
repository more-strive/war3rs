
void FUN_6f035010(void)

{
  int iVar1;
  undefined4 *puVar2;
  int in_ECX;
  uint uVar3;
  
  uVar3 = 1;
  if (1 < *(uint *)(in_ECX + 0x20)) {
    do {
      iVar1 = *(int *)(*(int *)(in_ECX + 0x10) + uVar3 * 4);
      puVar2 = (undefined4 *)FUN_6f0528b0(in_ECX + 0x48);
      uVar3 = uVar3 + 1;
      *(undefined4 *)(iVar1 + 4) = *puVar2;
    } while (uVar3 < *(uint *)(in_ECX + 0x20));
  }
  *(int *)(in_ECX + 0x44) = *(int *)(in_ECX + 0x44) + 1;
  return;
}

