
void FUN_6f3e79d0(void)

{
  int *piVar1;
  int iVar2;
  int *piVar3;
  int in_ECX;
  undefined1 local_34 [36];
  undefined1 local_10 [4];
  undefined4 local_c;
  float local_8;
  
  local_8 = *(float *)(in_ECX + 0x1d4);
  if (*(float *)(in_ECX + 0x1d4) < DAT_6fb5939c) {
    local_8 = DAT_6fb5939c;
  }
  FUN_6f043700(&local_8,0xd01b2,in_ECX,0,0);
  piVar1 = (int *)FUN_6f3f85b0();
  iVar2 = FUN_6f3e1ec0(piVar1,0,1);
  if (iVar2 == 0) {
    piVar3 = *(int **)(in_ECX + 0x30);
    if (piVar3 == (int *)0x0) {
      piVar3 = (int *)FUN_6f038ae0();
    }
    iVar2 = FUN_6f668e40();
    if (iVar2 == 3) {
      FUN_6f6a63f0();
    }
    FUN_6f053b90();
    (**(code **)(*piVar3 + 0xec))();
    iVar2 = FUN_6f8a1480();
    if (iVar2 != 0) {
      local_c = DAT_6fb593bc;
    }
    FUN_6f685690(&local_c,0x10,piVar3,0,0x16);
    (**(code **)(*piVar1 + 0x120))(local_10,local_34,0,0);
    FUN_6f3ddd60(*(undefined4 *)(in_ECX + 0x1d8),1);
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) | 0x4000;
  }
  return;
}

