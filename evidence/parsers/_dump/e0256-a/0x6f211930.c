
uint * FUN_6f211930(uint param_1,int param_2)

{
  uint uVar1;
  uint uVar2;
  uint *puVar3;
  int iVar4;
  int in_ECX;
  
  uVar1 = FUN_6f17a710();
  if (*(uint *)(in_ECX + 0x28) != 0xffffffff) {
    uVar2 = *(uint *)(in_ECX + 0x28) & uVar1;
    for (puVar3 = *(uint **)(*(int *)(in_ECX + 0x20) + 8 + uVar2 * 0xc); 0 < (int)puVar3;
        puVar3 = *(uint **)(*(int *)(*(int *)(in_ECX + 0x20) + uVar2 * 0xc) + 4 + (int)puVar3)) {
      if ((*puVar3 == uVar1) && (puVar3[5] == param_1)) {
        return puVar3;
      }
    }
  }
  if (param_2 == 0) {
    puVar3 = (uint *)0x0;
  }
  else {
    puVar3 = (uint *)FUN_6f21ca60(uVar1,0,0);
    *puVar3 = uVar1;
    puVar3[5] = param_1;
    iVar4 = FUN_6f6ace60();
    if (iVar4 != 0) {
      puVar3[0xc] = puVar3[0xc] | 2;
      return puVar3;
    }
    iVar4 = FUN_6f32df80();
    if (iVar4 != 0) {
      puVar3[0xc] = puVar3[0xc] | 4;
      return puVar3;
    }
    iVar4 = FUN_6f66ec30();
    if (iVar4 != 0) {
      puVar3[0xc] = puVar3[0xc] | 8;
      return puVar3;
    }
  }
  return puVar3;
}

