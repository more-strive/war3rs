
uint FUN_6f117e50(int param_1)

{
  int iVar1;
  int iVar2;
  int in_ECX;
  uint uVar3;
  uint *puVar4;
  uint local_8;
  
  if (param_1 != 0) {
    puVar4 = (uint *)(in_ECX + 0x1c);
    local_8 = 0;
    do {
      uVar3 = *puVar4;
      if ((int)uVar3 < 0) {
        if ((*(uint *)(DAT_6fbe40a8 + 0x3c) <= (uVar3 & 0x7fffffff)) ||
           (*(int *)(*(int *)(DAT_6fbe40a8 + 0x2c) + uVar3 * 8) != -2)) goto LAB_6f117ed0;
LAB_6f117ea7:
        if ((int)uVar3 < 0) {
          iVar2 = *(int *)(DAT_6fbe40a8 + 0x2c);
          uVar3 = uVar3 & 0x7fffffff;
        }
        else {
          iVar2 = *(int *)(DAT_6fbe40a8 + 0xc);
        }
        iVar1 = *(int *)(iVar2 + 4 + uVar3 * 8);
        iVar2 = 0;
        if (*(uint *)(iVar1 + 0x18) == puVar4[1]) {
          iVar2 = iVar1;
        }
      }
      else {
        if ((uVar3 < *(uint *)(DAT_6fbe40a8 + 0x1c)) &&
           (*(int *)(*(int *)(DAT_6fbe40a8 + 0xc) + uVar3 * 8) == -2)) goto LAB_6f117ea7;
LAB_6f117ed0:
        iVar2 = 0;
      }
      if (iVar2 == param_1) {
        return local_8;
      }
      local_8 = local_8 + 1;
      puVar4 = puVar4 + 3;
    } while (local_8 < 0xc);
  }
  return 0xffffffff;
}

