
void FUN_6f3db5c0(undefined4 param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int *in_ECX;
  
  iVar1 = FUN_6f4199f0(param_1);
  iVar2 = (**(code **)(*in_ECX + 0x360))();
  iVar3 = (**(code **)(*in_ECX + 0x364))();
  FUN_6f1c3330(param_1);
  if (iVar2 * iVar1 != 0) {
    FUN_6f23db10(-(iVar2 * iVar1),0,0,0);
  }
  if (iVar3 * iVar1 != 0) {
    FUN_6f23db50(-(iVar3 * iVar1),0,0,0);
  }
  return;
}

