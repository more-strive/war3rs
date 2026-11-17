
bool FUN_6f3ddd60(int param_1,int *param_2)

{
  bool bVar1;
  uint uVar2;
  int *piVar3;
  int in_ECX;
  int iVar4;
  
  uVar2 = (uint)param_2;
  if (param_1 == 0) {
    return false;
  }
  iVar4 = *(int *)(in_ECX + 0x1c4);
  if (iVar4 != 0) {
    if (param_2 == (int *)(*(uint *)(in_ECX + 0x20) >> 8 & 1)) goto LAB_6f3dddda;
    FUN_6f3eda10(0);
    iVar4 = 0;
  }
  param_2 = *(int **)(in_ECX + 0x30);
  if (param_2 == (int *)0x0) {
    param_2 = (int *)FUN_6f038ae0();
  }
  FUN_6f64c440((uVar2 != 0) + '#');
  (**(code **)(*param_2 + 0x8c))(4,0,1);
  FUN_6f3e4860();
LAB_6f3dddda:
  piVar3 = (int *)(in_ECX + 0x198);
  if (uVar2 == 0) {
    piVar3 = (int *)(in_ECX + 0x194);
  }
  bVar1 = *piVar3 <= iVar4 + param_1;
  iVar4 = iVar4 + param_1;
  if (bVar1) {
    iVar4 = *piVar3;
  }
  if (uVar2 != 0) {
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) | 0x100;
    *(int *)(in_ECX + 0x1c4) = iVar4;
    return bVar1;
  }
  *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xfffffeff;
  *(int *)(in_ECX + 0x1c4) = iVar4;
  return bVar1;
}

