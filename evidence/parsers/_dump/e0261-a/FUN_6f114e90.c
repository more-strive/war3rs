
void FUN_6f114e90(uint param_1,int param_2,int param_3,int param_4)

{
  int in_ECX;
  uint uVar1;
  int iVar2;
  int *piVar3;
  undefined4 *puVar4;
  
  if (param_1 == 0xffffffff) {
    param_1 = 0;
    uVar1 = 2;
  }
  else {
    uVar1 = param_1 + 1;
  }
  *(uint *)(in_ECX + 0x88) = *(uint *)(in_ECX + 0x88) & 0xffefffff;
  if (param_1 < uVar1) {
    puVar4 = (undefined4 *)(in_ECX + 0x74 + param_1 * 4);
    piVar3 = (int *)(in_ECX + 0x50 + param_1 * 0x20);
    iVar2 = uVar1 - param_1;
    do {
      if (*piVar3 != 0) {
        FUN_6f0f6ec0(0,*piVar3);
      }
      *puVar4 = 0xffffffff;
      piVar3 = piVar3 + 8;
      puVar4 = puVar4 + 1;
      iVar2 = iVar2 + -1;
    } while (iVar2 != 0);
  }
  if (param_2 != 0) {
    FUN_6f114f30();
  }
  if (param_3 != 0) {
    FUN_6f114f50();
  }
  if (param_4 != 0) {
    *(uint *)(in_ECX + 0x88) = *(uint *)(in_ECX + 0x88) & 0xcfffffff;
  }
  return;
}

