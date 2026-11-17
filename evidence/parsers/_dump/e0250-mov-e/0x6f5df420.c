
void FUN_6f5df420(int param_1,int param_2)

{
  int iVar1;
  int in_ECX;
  undefined4 *puVar2;
  undefined1 local_8 [4];
  
  iVar1 = param_1;
  if ((param_1 != 0) && (param_2 != 0)) {
    param_1 = *(undefined4 *)(in_ECX + 0x70);
    puVar2 = &param_1;
    FUN_6f5df1e0(local_8);
    FUN_6f0528b0(puVar2);
    *(int *)(iVar1 + 0x28) = param_2;
  }
  return;
}

