
bool FUN_6f8adb80(int param_1,int *param_2)

{
  int iVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  int iVar4;
  int in_ECX;
  int *piVar5;
  undefined4 *puVar6;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  iVar4 = param_1 + 0x164;
  if (param_1 == 0) {
    iVar4 = in_ECX + 0x44;
  }
  piVar5 = param_2 + 0x59;
  if (param_2 == (int *)0x0) {
    piVar5 = (int *)(in_ECX + 0x44);
  }
  if (param_1 == 0) {
    uVar2 = *(undefined4 *)(in_ECX + 0x34);
  }
  else {
    uVar2 = *(undefined4 *)(param_1 + 0x34);
  }
  if (param_2 == (int *)0x0) {
    iVar1 = *(int *)(in_ECX + 0x34);
    local_1c = *(undefined4 *)(in_ECX + 0x58);
    local_18 = *(undefined4 *)(in_ECX + 0x60);
    local_8 = DAT_6fbb81d4;
  }
  else {
    iVar1 = param_2[0xd];
    puVar6 = &local_10;
    (**(code **)(*param_2 + 0xb8))(puVar6);
    FUN_6f03b720(puVar6);
    local_1c = local_10;
    local_18 = local_c;
  }
  local_28 = local_1c;
  local_24 = local_18;
  local_20 = local_8;
  local_14 = local_8;
  uVar3 = FUN_6f668680();
  iVar4 = FUN_6f03c310(&local_28,5000,iVar4,uVar2,piVar5,iVar1,0,uVar3);
  return iVar4 != -1;
}

