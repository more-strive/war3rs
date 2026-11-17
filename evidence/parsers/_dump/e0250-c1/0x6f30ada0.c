
bool FUN_6f30ada0(undefined4 param_1)

{
  int iVar1;
  int iVar2;
  int in_ECX;
  
  iVar1 = (**(code **)(*(int *)(in_ECX + 4) + 0x10))(param_1);
  iVar2 = (**(code **)(*(int *)(in_ECX + 0x10) + 0x10))(param_1);
  return iVar2 != 0 || iVar1 != 0;
}

