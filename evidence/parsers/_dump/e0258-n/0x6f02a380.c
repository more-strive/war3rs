
undefined4 FUN_6f02a380(undefined4 param_1)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 in_ECX;
  undefined4 in_EDX;
  undefined4 local_8;
  
  iVar1 = FUN_6f04efb0();
  iVar2 = FUN_6f021fb0();
  if (((*(int *)(iVar2 + 4) != 0) || (*(int *)(iVar2 + 8) != 0)) &&
     (iVar2 = FUN_6f022250(in_ECX,in_EDX), iVar2 != 0)) {
    uVar3 = FUN_6f022080(in_ECX,in_EDX,param_1);
    return uVar3;
  }
  local_8 = 0;
  if (*(int *)(iVar1 + 4) != 0) {
    FUN_6f18b1a0(in_EDX);
  }
  FUN_6f18aff0(in_EDX,&local_8,param_1);
  return local_8;
}

