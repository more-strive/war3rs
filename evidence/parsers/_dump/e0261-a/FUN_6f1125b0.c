
void FUN_6f1125b0(undefined4 param_1,undefined4 *param_2)

{
  int iVar1;
  int iVar2;
  int in_ECX;
  
  iVar2 = FUN_6f114340(param_1);
  iVar1 = *(int *)(in_ECX + 0x40);
  *(int *)(in_ECX + 0x74) = iVar2;
  *param_2 = *(undefined4 *)(iVar1 + iVar2 * 8);
  param_2[1] = *(undefined4 *)(iVar1 + 4 + iVar2 * 8);
  return;
}

